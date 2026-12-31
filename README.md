# Agni Lekh by AgneaxOS

**Agni Lekh** (version **1.0.0**) is a fast, native Linux word processor built in Rust for **AgneaxOS**. It is designed to give you a clean, familiar, and distraction-free writing experience with full offline privacy and native performance.

---

## Screenshots & Walkthrough Video

> **Walkthrough Video**: [Watch `agni-lekh-walkthrough.mp4`](docs/media/agni-lekh-walkthrough.mp4)

| Home & Quick Guide (System Theme) | File -> New (15 Daily-Life Templates) |
|---|---|
| ![Home & Quick Guide](docs/media/screenshots/01_home_system.png) | ![15 Daily-Life Templates](docs/media/screenshots/02_file_new_templates.png) |

| Options -> General (System Theme & Accent) | Invoice Template |
|---|---|
| ![Options General](docs/media/screenshots/03_options_settings.png) | ![Invoice Template](docs/media/screenshots/04_invoice_template.png) |

| Dark Mode + Saffron Accent | Focus Mode |
|---|---|
| ![Dark Mode + Saffron](docs/media/screenshots/05_dark_saffron.png) | ![Focus Mode](docs/media/screenshots/06_focus_mode.png) |

| About Agni Lekh v1.0.0 |
|---|
| ![About Agni Lekh v1.0.0](docs/media/screenshots/07_about_1_0_0.png) |

---

## 1. Key Features

- **Complete Ribbon Interface**:
  - **File (Backstage)**: Create blank documents or choose from 14 daily-life templates (Quick Guide, Formal Letter, Modern Résumé, Project Report, Invoice, Meeting Notes, Leave Application, Project Proposal, Study Notes, Daily Planner, Monthly Budget, Recipe Card, Certificate, Workshop Agenda), open recent files, view document info, export to PDF/formats, print, and configure settings in **Options**.
  - **Home**: Clipboard (Cut, Copy, Paste, Format Painter), Font family & size, Bold, Italic, Underline, Strikethrough, Subscript/Superscript, Text Highlight, Font Color, Paragraph alignment, Bullets & Numbering, Line spacing, Styles gallery, and Find & Replace.
  - **Insert**: Cover pages, Blank pages, Page breaks, Tables (custom rows/columns), Pictures, Shapes, Icons, Charts, Links, Bookmarks, Cross-references, Headers & Footers, Page Numbers, Text Boxes, Equations, and Symbols.
  - **Draw**: Freehand pen/highlighter tools and Clear Formatting.
  - **Design**: Document themes, Color palettes, Fonts, Paragraph spacing, Watermarks, Page Color, and Page Borders.
  - **Layout**: Margins, Page Orientation (Portrait/Landscape), Paper Size, Columns, Breaks, Line Numbers, Hyphenation, Indents, and Spacing.
  - **References**: Table of Contents, Footnotes, Endnotes, Citations & Bibliography, Captions, and Index.
  - **Mailings**: Envelopes, Labels, and Mail Merge.
  - **Review**: Spelling & Grammar proofing, Word Count, Read Aloud, Comments, Track Changes (Accept/Reject), Compare, and Restrict Editing.
  - **View**: Print Layout, Read Mode, Web Layout, Outline, Draft, Markdown Source, Focus Mode, Immersive Reader, Ruler, Gridlines, Navigation Pane, Zoom controls, Dark Page Switch (`Switch Modes`), Interface Theme, and Accent Colour.
- **System-Default Appearance & Accent Themes**:
  - **Interface Theme**: Defaults to **Use system setting** (follows your OS light/dark mode automatically), or can be set to **Light** or **Dark** in **File -> Options -> General** or **View -> Dark Mode -> Interface Theme**.
  - **Accent Colour**: Defaults to **Use system setting**, or can be customized in **File -> Options -> General** and **View -> Dark Mode -> Accent Colour** with six built-in presets: **Saffron**, **Ocean**, **Emerald**, **Rani pink**, **Violet**, and **Gold**.
- **Distraction-Free Writing**:
  - **Focus Mode**: Hides the ribbon and side panes so you can focus purely on your document.
  - **Navigation Pane**: Browse document headings, pages, and search results.
- **Document Format Support**:
  - Read & write `.docx`, `.docm`, `.dotx`, `.dotm`, `.md`, `.html`, `.txt`.
  - Open `.doc` (legacy binary Word), `.odt`, `.rtf`.
  - Export high-fidelity `.pdf` and render `.png` page images.
- **Multilingual & Devanagari Support**:
  - Full Unicode bidirectional shaping via HarfBuzz (`harfrust`) and automatic system font fallback (including Devanagari / Hindi scripts).

---

## 2. Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+N` | New document |
| `Ctrl+O` | Open document |
| `Ctrl+S` | Save document |
| `Ctrl+P` | Print / Print preview |
| `Ctrl+Z` / `Ctrl+Y` | Undo / Redo |
| `Ctrl+B` / `Ctrl+I` / `Ctrl+U` | Bold / Italic / Underline |
| `Ctrl+F` | Find |
| `Ctrl+H` | Find and Replace |
| `Alt+Q` | Search commands |
| `Alt` or `F10` | Show ribbon KeyTips |
| `Esc` | Exit Focus Mode or close dialogs |

---

## 3. Command-Line Tool (`agni-lekh-cli`)

Agni Lekh includes a headless CLI tool `agni-lekh-cli` for automation, batch conversion, and inspection:

```bash
# Convert between formats (docx, pdf, odt, rtf, html, md, txt)
agni-lekh-cli convert document.md document.docx
agni-lekh-cli convert document.docx document.pdf

# Inspect document stats (pages, words, paragraphs, properties)
agni-lekh-cli info document.docx

# Extract plain text
agni-lekh-cli text document.docx

# Render page 1 to PNG
agni-lekh-cli render document.docx page1.png

# List all 680+ available commands
agni-lekh-cli commands
```

---

## 4. Installation & Building (`.deb` for Linux)

### Install the `.deb` package
```bash
sudo apt install ./agni-lekh_1.0.0_amd64.deb
```

### Build the `.deb` package from source
```bash
./packaging/linux/build-deb.sh
```
This compiles `agni-lekh` and `agni-lekh-cli` in release mode and creates `agni-lekh_1.0.0_amd64.deb` in the parent directory.

---

## 5. Architecture

Agni Lekh is organized as a layered Rust workspace (`unsafe_code = "forbid"`):
- `agnilekh-geom` (L0): Geometry, units, and image decoding.
- `agnilekh-doc` & `agnilekh-fonts` (L1): Document tree model and font database.
- `agnilekh-layout`, `agnilekh-docx`, `agnilekh-docbin`, `agnilekh-formats` (L2): Page layout engine and file format codecs.
- `agnilekh-render` & `agnilekh-pdf` (L3): Page rasterization and PDF export.
- `agnilekh-engine` (L4): Document session, undo/redo history, and command registry.
- `agnilekh-mcp` & `agnilekh-zotero` (L5): Automation/MCP server and citation integration.
- `agnilekh-ui-egui` (L6): Native desktop UI built with `egui` and `wgpu`.
- `apps/agni-lekh` & `apps/agni-lekh-cli`: Desktop application and CLI binaries.

---

## 6. License

Dual-licensed under **MIT** or **Apache-2.0**. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and [NOTICE](NOTICE).
