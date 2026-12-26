# PWDS Strike Launcher — Project Overview

**PWDS Strike Launcher** is the unified native Rust/egui desktop suite manager for all **27 PWDS Strike applications** published under `github.com/Gerbzz/*Strike`.

---

## Architecture

The workspace is organized into three shared library crates and four application targets:

| Path | Package | Role |
| --- | --- | --- |
| `crates/core` | `artcraft-launcher-core` | Compiles `assets/branding/strike-catalog.toml` and app icons offline via `build.rs`; parses GitHub Releases, SemVer versions, and Windows/cross-platform asset names (`<RepoName>-windows-x64.zip`, `<stem>-<version>-windows-<arch>-portable.zip`, `.msi`). |
| `crates/native` | `artcraft-launcher-native` | GitHub release queries (`Gerbzz/*`), local binary discovery (`detect.rs`), transactional portable ZIP unpacking (`portable.rs`), per-file SHA-256 receipts and crash-safe rollback (`verified_inventory.rs`), isolated storage (`paths.rs`), and Windows autostart (`login.rs`). |
| `crates/ui-egui` | `artcraft-launcher-ui-egui` | Native `egui 0.37` interface with PWDS Strike branding (`brand.rs`), app grid/table views, detail pages, font manager, and settings dialogs. |
| `apps/artcraft-launcher` | `artcraft-launcher` | Desktop GUI shell (`eframe` + `wgpu`, Direct3D 12 / OpenGL fallback), system tray, single-instance guard, and embedded Windows icon/VERSIONINFO resources (`pwds-strike-launcher.exe`). |
| `apps/artcraft-launcher-helper` | `artcraft-launcher-helper` | Elevated Windows Installer helper binary (`artcraft-launcher-helper.exe`) for machine-scoped MSI operations. |
| `apps/craft-ai-mcp` | `artcraft-launcher-mcp` | Console MCP gateway (`craft-ai-mcp.exe`) for optional local AI client integrations. |
| `apps/artcraft-launcher-web` | `artcraft-launcher-web` | WebAssembly catalog preview target. |

---

## Upstream Baseline

| Component | Upstream Repository | Pinned Revision | License |
| --- | --- | --- | --- |
| Craft Launcher | `storytold/craft-launcher` | `10dec94b65ab8c09909cb20f71c106be2e58e64c` (`v0.21.3`) | `MIT OR Apache-2.0` |
| `craft-libs` | `storytold/craft-libs` | `90305da643fad5c4547b8dcf152bb1ea4b051d7a` | `MIT OR Apache-2.0` |
| `craft-ai-integrations` | `storytold/craft-ai-integrations` | `0d76ea02a06299a5a6eee1993863fbcafe9c2cc3` | `MIT OR Apache-2.0` |
| `egui` / `eframe` fork | `storytold/egui` | `327a96f97134fe6b677b902a02534d4583043c4c` (`0.37`) | `MIT OR Apache-2.0` |
| `winit` fork | `storytold/winit` | `60d49bec0ab21a0f085dd0f89587771d42fdeda4` | `Apache-2.0` |

See [ATTRIBUTION.md](ATTRIBUTION.md) and [NOTICE](NOTICE) for full third-party provenance and license notices.

---

## PWDS Strike Customizations & Boundaries

- **Offline 27-App Catalog (`assets/branding/strike-catalog.toml`):** All 27 Strike applications (`FilmStrike`, `PhotoStrike`, `VectorStrike`, `LightStrike`, `EffectStrike`, `AnimateStrike`, `DesignStrike`, `FigStrike`, `AudioStrike`, `CADStrike`, `ModelStrike`, `FontStrike`, `MediaStrike`, `StreamStrike`, `GridStrike`, `WordStrike`, `SlideStrike`, `PDFStrike`, `NoteStrike`, `CodeStrike`, `DemoStrike`, `ReplayStrike`, `SkinStrike`, `MapStrike`, `GameStrike`, `HungerStrike`, `SkyStrike`) are bundled offline with first-party icons under `assets/branding/app-icons/` and `assets/branding/nightly-icons/`, `Gerbzz/*` repositories, rename aliases (`ClipStrike` -> `FilmStrike`, `BlendStrike` -> `ModelStrike`), and binary stem aliases matching each repo's release artifact.
- **No Upstream ArtCraft Network Calls:** Upstream `getartcraft.com` hosted catalogs (`hosted_catalog.rs`), announcements (`notices.rs`), release feeds (`backend.rs`), and `storytold/craft-launcher` self-updates (`self_update.rs`) are disabled. Release checks target `github.com/Gerbzz/*` directly.
- **Isolated Storage & Portable Mode:**
  - Standard Windows storage: `%APPDATA%\PWDS-Strike-Launcher` (`app.ron`, `installed.json`, `logs\`, `apps\`).
  - Portable mode: place `portable.txt` next to `pwds-strike-launcher.exe` to isolate all data and cache into `PWDSStrikeLauncherData\`.
  - Per-user MSI default install folder: `%LOCALAPPDATA%\Programs\PWDS\StrikeLauncher`.
- **Standardized Release & Local Discovery Contract:**
  - Recognizes both `<RepoName>-windows-x64.zip` (e.g., `FilmStrike-windows-x64.zip`) and versioned `-portable.zip` / `.msi` GitHub release assets, binding versions to the release tag and reading `build-manifest.json` / `strike-app.json` metadata.
  - Discovers locally staged Strike builds from `PWDS_STRIKE_APPS_DIR` (if set), sibling suite folders next to the launcher directory, `%APPDATA%\PWDS-Strike-Launcher\apps\`, `%LOCALAPPDATA%\Programs\PWDS\`, and `C:\Dev\apps\`.

---

## Build & Release Workflow

### Local Build (Rust 1.95+, Edition 2024)

```powershell
cargo metadata --no-deps
cargo build --release --locked -p artcraft-launcher -p artcraft-launcher-helper -p artcraft-launcher-mcp --target x86_64-pc-windows-msvc
```

### Windows x64 Release Packaging (`.github/workflows/release-windows.yml`)

Triggered on `workflow_dispatch` and `v*` git tags on `windows-latest`:

1. Validates `strike-app.json`, the 27-app count in `assets/branding/strike-catalog.toml`, and `packaging/windows/check-icons.ps1`.
2. Builds statically linked (`+crt-static`) Windows x64 release binaries (`pwds-strike-launcher.exe`, `artcraft-launcher-helper.exe`, `craft-ai-mcp.exe`) with embedded PWDS icon/VERSIONINFO resources (`ARTCRAFT_LAUNCHER_REQUIRE_WINRES=1`) and verifies PE machine (`0x8664`) and subsystem headers.
3. Builds and validates the per-user WiX v5 MSI installer (`pwds-strike-launcher-<version>-windows-x64.msi`) with ICE50 icon checks and `packaging/windows/check-install-policy.ps1`.
4. Packages `PWDS-Strike-Launcher-windows-x64.zip` containing `pwds-strike-launcher.exe`, `artcraft-launcher-helper.exe`, `craft-ai-mcp.exe`, `portable.txt`, `strike-app.json`, `build-manifest.json`, and license/attribution docs, plus outer `build-manifest.json` and `SHA256SUMS.txt`.
5. Uploads the workflow artifact and publishes a GitHub Release automatically on `v*` tags.
