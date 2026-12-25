# Source Scope & Security Boundaries

## Purpose

**PWDS Strike Launcher** is the unified native Rust/egui desktop suite manager for all **26 PWDS Strike applications** (`github.com/Gerbzz/*Strike`).

## Offline Catalog & Release Authority

- **Bundled 26-App Catalog:** `assets/branding/strike-catalog.toml` is compiled offline into `artcraft-launcher-core` by `crates/core/build.rs`. No build-time or runtime network calls to `getartcraft.com` are made.
- **GitHub Release Discovery:** Release lookups query only `github.com/Gerbzz/<Repo>` (plus declared `former_repo` redirects such as `Gerbzz/ClipStrike` for `FilmStrike`).
- **Upstream Self-Update & Feeds Disabled:** `crates/native/src/self_update.rs`, `crates/native/src/hosted_catalog.rs`, `crates/native/src/notices.rs`, and `crates/native/src/backend.rs` disable upstream `storytold/craft-launcher` self-update checks, `getartcraft.com` hosted catalog overrides, and upstream announcement feeds.

## Local Storage & App Discovery

- **Windows Data Directory:** `%APPDATA%\PWDS-Strike-Launcher` (settings in `app.ron`, manifests in `installed.json`, logs in `logs\`, launcher-installed apps in `apps\`). Portable mode is supported via `portable.txt` next to the executable (`PWDSStrikeLauncherData\`).
- **Windows App Detection (`crates/native/src/detect.rs`):**
  1. Launcher-managed manifest (`installed.json`).
  2. Windows Installer (MSI) registry entries registered under publisher `PWDS`.
  3. Local staged suite binaries in sibling folders next to the launcher directory (e.g. `<suite_root>\<AppName>\<AppName>.exe` or `<suite_root>\<AppName>.exe`, reading PE `ProductVersion` or `build-manifest.json`), `%APPDATA%\PWDS-Strike-Launcher\apps\<id>\`, and `%LOCALAPPDATA%\Programs\PWDS\<AppName>\`.

## Public Repository Hygiene

- No local machine paths, credentials, user databases, or private keys may be committed to this repository.
- First-party modified Cargo manifests omit `license.workspace = true` pending a final PWDS distribution license decision, while upstream `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE` files remain intact for upstream code attribution.
