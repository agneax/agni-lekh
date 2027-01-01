# Agni Lekh — Project Memory (`Memory.md`)

**Last Updated**: 2027-01-01  
**Version**: `1.0.3`  
**Repository**: https://github.com/agneax/agni-lekh  
**Release**: https://github.com/agneax/agni-lekh/releases/tag/v1.0.3  
**Target Platform**: Native Linux `.deb` (`amd64`, Ubuntu 24.04 / AgneaxOS)

---

## 1. Project Identity & Branding
- **Application Name**: Agni Lekh by AgneaxOS
- **Desktop App ID**: `os.agneax.agnilekh`
- **Binaries**: `agni-lekh` (GUI) and `agni-lekh-cli` (headless CLI)
- **Crate Naming**: `agni-lekh`, `agni-lekh-cli`, `agnilekh-*` (18-crate layered workspace)
- **App Icons**: Derived from `Agni Lekh by AgneaxOS.html` into `assets/app-icon/agni-lekh.svg`, `agni-lekh-1024.png`, and `assets/app-icon/hicolor/*/apps/os.agneax.agnilekh.{svg,png}` for `.deb` desktop integration.
- **In-App Title Bar**: Does **not** render the app icon or theme/accent shortcut buttons inside the app window.

---

## 2. Core UI/UX & Settings Decisions
- **System-Default Theme**: `Appearance::System` (`Use system setting`) is the default interface theme (`crates/ui-egui/src/theme.rs`). Users can override to Light or Dark in **File -> Options -> General** or **View -> Dark Mode -> Interface Theme**.
- **System-Default Accent Colour**: `AccentPreset::System` (`Use system setting`) is the default accent colour (`crates/ui-egui/src/theme.rs`, persisted in `Prefs`), with 6 built-in presets: `Saffron`, `Ocean`, `Emerald`, `RaniPink`, `Violet`, `Gold`. Controlled via **File -> Options -> General**, **View -> Dark Mode -> Accent Colour**, and the `ui.accent` command.
- **Status Bar**: Shows word count and estimated reading time (`"{words} words · {mins} min read"` in `crates/ui-egui/src/chrome.rs`).
- **Removed Upstream Features**:
  - Self-updater (`updates_ui`, `UPDATE_APP`, `updates_rt`, `ui.checkForUpdates`, `craft` `"update"` feature).
  - Account/Discord/community setup (`show_discord`, `ui.discord`, `Avatar`, `general.showCommunity`).
  - Non-Linux/non-`.deb` packaging (`macos`, `windows`, `freebsd`, `web`, `flatpak`, `rpm`, `AppImage`, `apps/wordcraft-web`).

---

## 3. Daily-Life Templates (15 Gallery Entries)
Defined in `crates/engine/src/sample.rs`, `crates/engine/src/cmd/file.rs`, `crates/ui-egui/src/backstage.rs`, and `crates/ui-egui/src/backstage/thumbs.rs`:
1. `Blank document`
2. `sample` — Agni Lekh Quick Guide
3. `letter` — Formal Letter
4. `resume` — Modern Résumé
5. `report` — Project Report
6. `invoice` — Invoice
7. `meeting` — Meeting Notes
8. `leave` — Leave Application
9. `proposal` — Project Proposal
10. `study` — Study Notes
11. `todo` — Daily Planner
12. `expense` — Monthly Budget
13. `recipe` — Recipe Card
14. `certificate` — Certificate
15. `agenda` — Workshop Agenda

---

## 4. Build, Packaging & CI/CD
- **Local `.deb` Build**: `./packaging/linux/build-deb.sh` compiles `agni-lekh` and `agni-lekh-cli` in `--release` (`CARGO_INCREMENTAL=0`) and outputs `../agni-lekh_<VERSION>_amd64.deb`.
  - Uses `--offline` locally, and automatically switches to online Cargo resolution when `CI=true` or `ALLOW_ONLINE=1`.
- **Workspace Lints**: `unsafe_code = "forbid"`, `clippy::cognitive_complexity = "deny"`, `clippy::wildcard_imports = "deny"`, `clippy::too_many_arguments = "deny"`.
- **Layering Check**: `cargo xtask layers` (verifies 18 crates with zero layering violations).
- **CI/CD Workflow**: `.github/workflows/ci-release.yml` runs tests + `cargo xtask layers` on `main` / PRs / `v*` tags, builds the `.deb` + `SHA256SUMS.txt`, and publishes to GitHub Releases.
  - Note: GitHub Actions hosted runners on `agneax/agni-lekh` currently require resolving GitHub Billing & plans (`"recent account payments have failed or your spending limit needs to be increased"`).

---

## 5. Documentation & Media
- Rewrote in simple, detailed English: `README.md`, `PRIVACY.md`, `SECURITY.md`, `ACCESSIBILITY.md`, `GLOSSARY.md`.
- Window-only screenshots & walkthrough video stored in `docs/media/screenshots/` (`01_home_system.png` .. `07_about_1_0_0.png`) and `docs/media/agni-lekh-walkthrough.mp4`, embedded in `README.md`.
