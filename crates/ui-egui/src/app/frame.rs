use super::{Status, AgniLekhApp, canvas, chrome, documents, panes, read_aloud, ribbon, zotero};
use craft::platform::clock::monotonic_ms;
use craft::theme::variant::Tone;
use craft::ui::bars::StatusMessage;
use craft::ui::contract::Bind;
use craft::ui::runtime::commands::{CommandState, Commands as _, WindowCommand};
use craft::ui::runtime::env::ShellRegions;
use craft::ui::shell::{AppShell, ScreenModeSet, Slot, SlotSize};

use crate::i18n;
use crate::language_packs;

/// How long the status bar shows a message, in milliseconds.
pub(crate) const STATUS_MS: f64 = 6000.0;
/// How long [`AgniLekhApp::status_long`] shows one: a warning that is easy to miss in six seconds.
const STATUS_LONG_MS: f64 = 20000.0;

impl AgniLekhApp {
    /// The same file and cause on the status bar and on the Start screen.
    pub(crate) fn open_failure_message(path: &str, error: &str) -> String {
        let dir = crate::chrome::interface_direction();
        i18n::fmt(crate::tl!("Couldn't open {path}: {error}"), &[("path", &craft::i18n::path(path, dir)), ("error", error)])
    }

    /// A file that wouldn't open (#1103): log it, and say on the status bar which file and why,
    /// whatever handed it over (the command line, a macOS open event, a drop). Returns the message.
    pub fn report_open_failure(&mut self, path: &str, error: &str) -> String {
        log::warn!("{path}: {error}");
        let msg = Self::open_failure_message(path, error);
        self.post_status(msg.clone(), STATUS_MS, Tone::Bad);
        msg
    }

    /// Sets a temporary status message in the bottom status bar.
    pub fn status(&mut self, s: impl Into<String>) {
        self.post_status(s.into(), STATUS_MS, Tone::Neutral);
    }

    /// A status message that stays [`STATUS_LONG_MS`] instead of the usual six seconds.
    pub fn status_long(&mut self, s: impl Into<String>) {
        self.post_status(s.into(), STATUS_LONG_MS, Tone::Neutral);
    }

    fn post_status(&mut self, text: String, ms: f64, tone: Tone) {
        self.status = Some(Status { text, until: monotonic_ms() + ms, tone });
    }

    /// The message the status bar shows now, until its time is up.
    pub(crate) fn status_message(&self) -> Option<StatusMessage> {
        let s = self.status.as_ref().filter(|s| monotonic_ms() < s.until)?;
        Some(StatusMessage::new(s.text.clone()).tone(s.tone))
    }

    /// Document title for the title bar (and the suggested file name). An untitled document is
    /// named in the interface language, as `Document1` is in English.
    pub fn title_stem(&self) -> String {
        let mut title = match &self.session.path {
            Some(p) => p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| tl!("Document1").into()),
            None => match &self.session.file_name {
                Some(name) => name.clone(),
                None if self.session.doc.core.title.is_empty() => {
                    documents::untitled_title(&self.session.resolved_filenames().0).unwrap_or_else(|| tl!("Document1").into())
                }
                None => self.session.doc.core.title.clone(),
            },
        };
        // X11 converts window titles to C strings, which cannot contain NUL (#3634).
        title.retain(|c| c != '\0');
        if title.is_empty() { tl!("Document1").into() } else { title }
    }

    /// Tell the host whether the document has unsaved changes ([`Services::on_dirty`]).
    pub(super) fn report_dirty(&self) {
        if let Some(f) = &self.services.on_dirty {
            f(self.session.dirty || panes::has_comment_drafts(self));
        }
    }

    /// Draw the window: the File page, the empty-window chrome, or the document window, as one
    /// shell. The shell owns the screen mode and the dropped-down ribbon while it draws; both are
    /// handed in as values and read back after, so no body reads a stale copy. Returns the
    /// shell's regions; a window another command swapped in mid-draw returns none.
    pub(super) fn paint_window(&mut self, ui: &mut egui::Ui) -> ShellRegions {
        crate::announce::expose(self, ui.ctx());
        if self.chrome.ribbon_context_menu {
            self.chrome.ribbon_context_menu_tick = self.chrome.ribbon_context_menu_tick.wrapping_add(1);
        }
        // Keep chrome slots mounted in MemoView (preserving egui::Id) while forcing live runs
        // when focus sits outside the canvas or an AccessKit action arrives so Tab traversal,
        // programmatic focus requests, and keyboard-focus tooltips work without stale replay.
        let chrome_focus_live = (!self.canvas.focused(ui.ctx()) && ui.ctx().memory(|m| m.focused()).is_some())
            || ui.ctx().input(|i| i.events.iter().any(|e| matches!(e, egui::Event::AccessKitActionRequest(_))));
        if chrome_focus_live {
            self.chrome.focus_tick = self.chrome.focus_tick.wrapping_add(1);
        }
        // The status bar replays on this count; the layout is cached, and the bar reads it anyway.
        self.chrome.page_total = if self.has_document() { self.session.layout().pages.len() } else { 0 };
        let window = self.windows.shown();
        let stale = |app: &AgniLekhApp| app.windows.shown() != window;
        let mode = self.screen_mode();
        let dropped = self.ribbon_dropped;
        let key = self.windows.window_key();
        let ribbon_out = std::cell::RefCell::new(None);
        let shell = AppShell::new(key)
            .mode_set(ScreenModeSet::Document)
            .screen_mode(Bind::given(mode))
            .dropped(Bind::given(dropped))
            .window_title(self.window_title())
            .page(self.ui.backstage, crate::backstage::scope(), |_| None, crate::backstage::show)
            .title_bar_if(mode != craft::ui::shell::ScreenMode::Focus, AgniLekhApp::title_bar_slot_version, chrome::title_bar::show)
            .top(Slot::new("screenBar").screen_bar(), AgniLekhApp::screen_bar_slot_version, chrome::screen_bar::show)
            // The ribbon is a tab strip over a group row: its slots are as tall as it is and stack it. A slot of the
            // default size is one options bar high and lays its content in one line, which put the groups beside the
            // tabs and collapsed every one of them.
            .top(Slot::new("ribbonDrop").drops().size(SlotSize::Content), AgniLekhApp::ribbon_slot_version, |ui, _cx, app: &mut AgniLekhApp| {
                if !stale(app) {
                    let shown = ribbon::show(app, ui);
                    // A measuring run lays out no tabs; when the real run then replays, keep the last real output.
                    if !ui.is_sizing_pass() {
                        *ribbon_out.borrow_mut() = Some(shown);
                    }
                }
            })
            .top(Slot::new("ribbon").size(SlotSize::Content), AgniLekhApp::ribbon_slot_version, |ui, _cx, app: &mut AgniLekhApp| {
                if !stale(app) {
                    let shown = ribbon::show(app, ui);
                    // A measuring run lays out no tabs; when the real run then replays, keep the last real output.
                    if !ui.is_sizing_pass() {
                        *ribbon_out.borrow_mut() = Some(shown);
                    }
                }
            })
            // As tall as the bar: a failure's line under the message puts Install below the first line, and a slot of
            // the default size (one options bar high) clips it, so a press on it reached nothing.
            .top(Slot::new("languagePack").size(SlotSize::Content).visible(language_packs::bar_offer(self)), |_| None, language_packs::pack_bar)
            .status(true, AgniLekhApp::status_bar_slot_version, chrome::status_bar::show)
            .body(|ui, cx, app: &mut AgniLekhApp| {
                // The main window isn't moved or sized with the keyboard, so Alt+F7 and Alt+F8 pass on to Spelling and
                // Macros. A dialog is a window of its own and keeps them.
                for command in [WindowCommand::Move, WindowCommand::Size] {
                    cx.publish(command, CommandState::new().enabled(false));
                }
                if stale(app) {
                    return;
                }
                if !app.has_document() {
                    // The page area offers Blank document, Browse… and Home, so the empty window
                    // is not a dead end (#3126). The page itself stays empty until one is made or
                    // opened, as #1129 has it.
                    crate::canvas::empty_state(app, ui);
                    return;
                }
                panes::show(app, ui, |ui, _cx, app| {
                    if app.session.md_source.is_some() {
                        crate::md_source::show(app, ui);
                    } else {
                        canvas::show(app, ui);
                    }
                });
                if app.session.read_aloud.open && !stale(app) {
                    read_aloud::show(app, ui);
                }
            });
        let is_fullscreen = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));
        let is_maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        let is_windowed = !is_fullscreen && !is_maximized;
        let title = self.window_title();
        let out = if is_windowed {
            egui::Frame::NONE
                .corner_radius(egui::CornerRadius::same(12))
                .fill(ui.visuals().window_fill())
                .stroke(egui::Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color))
                .inner_margin(egui::Margin::same(4))
                .show(ui, |ui| {
                    paint_window_header(ui, &title, is_fullscreen, is_maximized);
                    shell.show(ui, self)
                })
                .inner
        } else {
            paint_window_header(ui, &title, is_fullscreen, is_maximized);
            shell.show(ui, self)
        };
        // The output belongs to the window that drew it: another window swapped in mid-draw
        // must not take its flags.
        if stale(self) {
            return ShellRegions::new(egui::Rect::NOTHING);
        }
        // `follow_screen_mode` maps one mode onto three view flags: write it back only on a change.
        if out.screen_mode != mode {
            self.follow_screen_mode(out.screen_mode);
        }
        if out.dropped != dropped {
            self.ribbon_dropped = out.dropped;
        }
        self.canvas.page_has_keys = self.canvas.focused(ui.ctx());
        // Keytips run outside the ribbon slots so legacy sequences and their hint still work when
        // no ribbon shows (Focus, Full Screen View) and anchor under the slim screen bar.
        let ribbon_visible =
            !self.ui.backstage && (out.screen_mode == craft::ui::shell::ScreenMode::Standard || self.ribbon_dropped) && !out.panels_hidden;
        let ribbon = match ribbon_out.into_inner() {
            Some(r) => {
                self.chrome.last_ribbon = Some(craft::menu::RibbonOutput {
                    shown: r.shown.clone(),
                    picked: None,
                    tab_ids: r.tab_ids.clone(),
                    controls: r.controls.clone(),
                    tabs: r.tabs,
                    row: r.row,
                });
                r
            }
            None if ribbon_visible => {
                self.chrome.ribbon_context_menu = false;
                match &self.chrome.last_ribbon {
                    Some(r) => craft::menu::RibbonOutput {
                        shown: r.shown.clone(),
                        picked: None,
                        tab_ids: r.tab_ids.clone(),
                        controls: r.controls.clone(),
                        tabs: r.tabs,
                        row: r.row,
                    },
                    None => ribbon::no_ribbon(),
                }
            }
            None => {
                self.chrome.ribbon_context_menu = false;
                self.chrome.last_ribbon = None;
                ribbon::no_ribbon()
            }
        };
        let screen_bar = out.regions.slots.iter().find(|(slot, _)| *slot == "screenBar").map(|(_, rect)| *rect);
        crate::keytips::show(ui, self, &ribbon, screen_bar);
        out.regions
    }

    /// Dialogs, panes and other overlays drawn over the window. A command that brings another
    /// window's state in ends the drawing: the rest would be the other window's.
    pub(super) fn show_overlays(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, regions: &ShellRegions) {
        let window = self.windows.shown();
        let moved = |app: &AgniLekhApp| app.windows.shown() != window;
        crate::font_download::tick(self);
        zotero::show_question(self);
        crate::dialogs::host::prepare(self);
        let had_dialogs = !self.dialog_host.is_empty();
        self.dialog_host.run(ui);
        crate::dialogs::host::settle(self, ctx);
        crate::dialogs::chrome::apply_modal_nudge(self, ui);
        if moved(self) {
            return;
        }
        if had_dialogs && self.dialog_host.is_empty() && !self.file_dialog_open() && !self.ui.backstage {
            self.canvas.focus_page(ctx);
            self.canvas.focus_pending = true;
            self.canvas.focus_page_after_pass();
            ctx.request_repaint();
        }
        self.refocus_after_chrome_click(ctx, regions);
        if let Some(url) = self.canvas.open_url.take() {
            open_in_new_tab(ctx, url);
        }
    }
}

/// Window features for a followed link on the web: the new page gets no `window.opener` back to
/// WordCraft's tab and no referrer (#3733).
#[cfg(any(target_arch = "wasm32", test))]
const NEW_TAB_FEATURES: &str = "noopener,noreferrer";

/// Draws a compact draggable window header with Minimize, Maximize/Restore, and Close buttons
/// on Linux when client-side decorations are active.
fn paint_window_header(ui: &mut egui::Ui, title: &str, is_fullscreen: bool, is_maximized: bool) {
    if !cfg!(target_os = "linux") || is_fullscreen {
        return;
    }
    let bar_h = 30.0;
    let (bar_rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), bar_h), egui::Sense::hover());
    let btn_w = 34.0;
    let btn_h = 24.0;
    let right_pad = 6.0;
    let gap = 2.0;
    let close_rect = egui::Rect::from_center_size(
        egui::pos2(bar_rect.right() - right_pad - btn_w * 0.5, bar_rect.center().y),
        egui::vec2(btn_w, btn_h),
    );
    let max_rect = egui::Rect::from_center_size(
        egui::pos2(close_rect.left() - gap - btn_w * 0.5, bar_rect.center().y),
        egui::vec2(btn_w, btn_h),
    );
    let min_rect = egui::Rect::from_center_size(
        egui::pos2(max_rect.left() - gap - btn_w * 0.5, bar_rect.center().y),
        egui::vec2(btn_w, btn_h),
    );

    let drag_rect = egui::Rect::from_min_max(bar_rect.min, egui::pos2(min_rect.left() - 4.0, bar_rect.max.y));
    let drag_resp = ui.interact(drag_rect, ui.id().with("win_drag"), egui::Sense::click_and_drag());
    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if drag_resp.double_clicked() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
    }

    let text_color = ui.visuals().text_color();
    ui.painter().text(
        bar_rect.center(),
        egui::Align2::CENTER_CENTER,
        title,
        egui::FontId::proportional(13.0),
        text_color,
    );

    paint_caption_btn(
        ui,
        min_rect,
        "win_min",
        false,
        egui::ViewportCommand::Minimized(true),
        |p, r, c| {
            let y = r.center().y + 2.0;
            p.line_segment([egui::pos2(r.center().x - 5.0, y), egui::pos2(r.center().x + 5.0, y)], egui::Stroke::new(1.4, c));
        },
    );

    paint_caption_btn(
        ui,
        max_rect,
        "win_max",
        false,
        egui::ViewportCommand::Maximized(!is_maximized),
        |p, r, c| {
            let sq = egui::Rect::from_center_size(r.center(), egui::vec2(9.0, 9.0));
            p.rect_stroke(sq, egui::CornerRadius::same(1), egui::Stroke::new(1.3, c), egui::StrokeKind::Inside);
        },
    );

    paint_caption_btn(
        ui,
        close_rect,
        "win_close",
        true,
        egui::ViewportCommand::Close,
        |p, r, c| {
            let d = 4.5;
            let center = r.center();
            p.line_segment([egui::pos2(center.x - d, center.y - d), egui::pos2(center.x + d, center.y + d)], egui::Stroke::new(1.4, c));
            p.line_segment([egui::pos2(center.x + d, center.y - d), egui::pos2(center.x - d, center.y + d)], egui::Stroke::new(1.4, c));
        },
    );
}

fn paint_caption_btn(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    id: &str,
    is_close: bool,
    cmd: egui::ViewportCommand,
    draw_glyph: impl FnOnce(&egui::Painter, egui::Rect, egui::Color32),
) {
    let resp = ui.interact(rect, ui.id().with(id), egui::Sense::click());
    if resp.hovered() {
        let bg = if is_close {
            egui::Color32::from_rgb(214, 58, 58)
        } else {
            ui.visuals().widgets.hovered.weak_bg_fill
        };
        ui.painter().rect_filled(rect, egui::CornerRadius::same(6), bg);
    }
    let fg = if resp.hovered() && is_close { egui::Color32::WHITE } else { ui.visuals().text_color() };
    draw_glyph(ui.painter(), rect, fg);
    if resp.clicked() {
        ui.ctx().send_viewport_cmd(cmd);
    }
}

/// Open a followed link in a new tab. On the web, eframe's `open_url` calls `window.open` without
/// `noopener`, so a page the document links to could navigate WordCraft's tab (#3733); the
/// desktop opens the system browser, which has no opener.
fn open_in_new_tab(ctx: &egui::Context, url: String) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = ctx;
        let window = js_sys::global();
        if let Ok(open) = js_sys::Reflect::get(&window, &"open".into()) {
            // A failed or blocked open is ignored, as eframe ignores it.
            let _ = js_sys::Function::from(open).call3(&window, &url.into(), &"_blank".into(), &NEW_TAB_FEATURES.into());
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    ctx.open_url(egui::OpenUrl::new_tab(url));
}

#[cfg(test)]
mod tests {
    /// #3733: a followed link opens with no opener and no referrer.
    #[test]
    fn new_tab_features_cut_the_opener_and_referrer() {
        let features: Vec<&str> = super::NEW_TAB_FEATURES.split(',').collect();
        assert!(features.contains(&"noopener") && features.contains(&"noreferrer"), "{features:?}");
    }
}
