<p align="center">
  <a href="https://gerbzz.github.io/PWDS-Strike-Launcher/"><strong>PWDS-Strike-Launcher website</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/PWDS-Strike-Launcher/releases/latest">Windows download</a>
  &nbsp; · &nbsp; <a href="https://gerbzz.github.io/PWDS-Strike-Launcher/#ch-timeline">Gallery</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/PWDS-Strike-Launcher/"><img src="docs/assets/app-logo.png" alt="PWDS Strike Launcher icon" width="120" /></a>
</p>

<h1 align="center">PWDS Strike Launcher</h1>

<p align="center">
  <strong>The native Rust/egui desktop hub for discovering, verifying, updating, and launching all 27 PWDS Strike applications.</strong>
</p>

<p align="center">
  Native Rust &amp; egui 0.37 &nbsp; · &nbsp; Windows x64 &nbsp; · &nbsp; <a href="LICENSE-MIT">MIT</a> / <a href="LICENSE-APACHE">Apache-2.0</a> &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/PWDS-Strike-Launcher/actions/workflows/release-windows.yml">Windows Release CI</a> &nbsp; · &nbsp; <a href="SOURCE_SCOPE.md">Source scope</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/PWDS-Strike-Launcher/"><img src="docs/assets/pwdsstrikelauncher-workspace.png" width="100%" alt="PWDS Strike Launcher dark catalog grid showing installed Strike apps, update actions, and live download progress" /></a>
</p>

<p align="center">
  <img src="docs/assets/pwdsstrikelauncher-overview.svg" alt="Discover all 27 Strike apps offline, verify SHA-256 installs, and launch from one native workspace." width="100%" />
</p>

Built on the open-source Craft Launcher foundation (`storytold/craft-launcher` @ `10dec94b`, `egui 0.37` + `craft-libs`) and published by **PWDS (Pro Web Dev Solutions)** with an offline-compiled 27-app Strike catalog, isolated `%APPDATA%\PWDS-Strike-Launcher` storage, disabled upstream ArtCraft feeds and self-updates, transactional SHA-256 verified installs, and automatic local suite binary detection.

## Quick Start

1. Download either the per-user Windows installer (`pwds-strike-launcher-0.22.0-windows-x64.msi`) or the portable archive (`PWDS-Strike-Launcher-windows-x64.zip`) from the [latest GitHub Release](https://github.com/Gerbzz/PWDS-Strike-Launcher/releases/latest).
2. Verify your download in PowerShell against `SHA256SUMS.txt` attached to the same release:
   ```powershell
   Get-FileHash .\PWDS-Strike-Launcher-windows-x64.zip -Algorithm SHA256
   ```
3. Run `pwds-strike-launcher.exe`. Local Strike builds in sibling folders (`<suite_root>\<AppName>\<AppName>.exe`), `%LOCALAPPDATA%\Programs\PWDS\`, `%APPDATA%\PWDS-Strike-Launcher\apps\`, or `PWDS_STRIKE_APPS_DIR` are discovered automatically.
4. Keep `portable.txt` next to `pwds-strike-launcher.exe` to store all configuration, logs, and installed apps inside `PWDSStrikeLauncherData\` instead of `%APPDATA%\PWDS-Strike-Launcher`.

## Workspace Gallery

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/pwdsstrikelauncher-list-dark.png"><img src="docs/assets/pwdsstrikelauncher-list-dark.png" width="100%" alt="PWDS Strike Launcher dark table view with version diffs, pin controls, and active downloads" /></a>
      <br/><strong>Compact table &amp; transfer controls</strong><br/>
      Compare installed vs. available versions inline, pin favorite apps, and pause or resume downloads.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/pwdsstrikelauncher-light-grid.png"><img src="docs/assets/pwdsstrikelauncher-light-grid.png" width="100%" alt="PWDS Strike Launcher light mode catalog grid" /></a>
      <br/><strong>Dark &amp; Light contrast modes</strong><br/>
      Runtime contrast checks adapt header marks and borders cleanly across studio dark and daylight themes.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/pwdsstrikelauncher-settings-appearance.png"><img src="docs/assets/pwdsstrikelauncher-settings-appearance.png" width="100%" alt="PWDS Strike Launcher appearance settings with Modern and Classic presets and live preview" /></a>
      <br/><strong>Theme presets &amp; live preview</strong><br/>
      Switch between Modern and Classic presets, scale text and icon density, and choose from six PWDS Strike header marks.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/pwdsstrikelauncher-fonts.png"><img src="docs/assets/pwdsstrikelauncher-fonts.png" width="100%" alt="PWDS Strike Launcher built-in font manager with custom specimen text and point-size slider" /></a>
      <br/><strong>Built-in Font Manager</strong><br/>
      Preview typography with custom specimen text, filter by favorites or category, and manage shared suite fonts.
    </td>
  </tr>
</table>

## Included Strike Suite Catalog (27 Apps)

| App | Repository | Focus |
| --- | --- | --- |
| **FilmStrike** *(was ClipStrike)* | `Gerbzz/FilmStrike` | Multitrack video editing, timeline effects, and export |
| **PhotoStrike** | `Gerbzz/PhotoStrike` | Layered raster image editing and retouching |
| **VectorStrike** | `Gerbzz/VectorStrike` | Precision vector illustration and SVG design |
| **LightStrike** | `Gerbzz/LightStrike` | RAW photography cataloging and color grading |
| **EffectStrike** | `Gerbzz/EffectStrike` | Motion graphics, VFX compositing, and rotoscoping |
| **AnimateStrike** | `Gerbzz/AnimateStrike` | 2D vector animation, tweens, and timeline rigs |
| **DesignStrike** | `Gerbzz/DesignStrike` | Page layout, print publishing, and editorial design |
| **FigStrike** | `Gerbzz/FigStrike` | UI design, prototyping, and component systems |
| **AudioStrike** | `Gerbzz/AudioStrike` | Multitrack DAW, audio mixing, and WAV mastering |
| **CADStrike** | `Gerbzz/CADStrike` | 2D/3D parametric CAD drafting and DWG drawings |
| **ModelStrike** *(was BlendStrike)* | `Gerbzz/ModelStrike` | 3D mesh modeling, inspection, and asset authoring |
| **FontStrike** | `Gerbzz/FontStrike` | Native UFO typeface design and glyph editor |
| **MediaStrike** | `Gerbzz/MediaStrike` | Fast native media playback and stream review |
| **StreamStrike** | `Gerbzz/StreamStrike` | Live streaming, scene switching, and capture studio |
| **GridStrike** | `Gerbzz/GridStrike` | Spreadsheets, formulas, tables, and XLSX workbooks |
| **WordStrike** | `Gerbzz/WordStrike` | Rich document writing, styling, and publishing |
| **SlideStrike** | `Gerbzz/SlideStrike` | Presentations, slide decks, and speaker layouts |
| **PDFStrike** | `Gerbzz/PDFStrike` | PDF page editing, review annotations, and forms |
| **NoteStrike** | `Gerbzz/NoteStrike` | Linked Markdown knowledge base and fast search |
| **CodeStrike** | `Gerbzz/CodeStrike` | Native code editor and developer workspace |
| **DemoStrike** | `Gerbzz/DemoStrike` | CS2 demo review, grenade discovery, and HLAE capture |
| **ReplayStrike** | `Gerbzz/ReplayStrike` | Instant gameplay replay capture and clip review |
| **SkinStrike** | `Gerbzz/SkinStrike` | Layered CS2 weapon finish authoring and PNG export |
| **MapStrike** | `Gerbzz/MapStrike` | Level blockout modeling and OBJ/VMAP export |
| **GameStrike** | `Gerbzz/GameStrike` | Game prototyping, scene tools, and asset pipeline |
| **HungerStrike** | `Gerbzz/HungerStrike` | Kitchen inventory, grocery receipts, and pantry tracker |
| **SkyStrike** | `Gerbzz/SkyStrike` | Ultra-low-latency native voice and vision desktop AI control |

## Development

<details>
<summary><strong>Workspace guide</strong> · Three shared crates and four application targets</summary>

| Path | Package | Role |
| --- | --- | --- |
| [`crates/core`](crates/core) | `artcraft-launcher-core` | Compiles `assets/branding/strike-catalog.toml` and app icons offline via `build.rs`; parses GitHub Releases, SemVer tags, and Windows ZIP/MSI assets. |
| [`crates/native`](crates/native) | `artcraft-launcher-native` | Queries `Gerbzz/*` GitHub Releases, discovers local installs (`detect.rs`), unpacks portable ZIPs transactionally (`portable.rs`), writes per-file SHA-256 receipts (`verified_inventory.rs`), and isolates storage (`paths.rs`). |
| [`crates/ui-egui`](crates/ui-egui) | `artcraft-launcher-ui-egui` | Native `egui 0.37` UI with PWDS Strike branding (`brand.rs`), grid/table views, detail drawers, theme builder, font manager, and 14 bundled locales. |
| [`apps/artcraft-launcher`](apps/artcraft-launcher) | `artcraft-launcher` | Desktop GUI shell (`pwds-strike-launcher.exe`) using `eframe` + `wgpu`, system tray, single-instance guard, and embedded Windows resources. |
| [`apps/artcraft-launcher-helper`](apps/artcraft-launcher-helper) | `artcraft-launcher-helper` | Elevated Windows Installer helper (`artcraft-launcher-helper.exe`) for machine-scoped MSI operations. |
| [`apps/craft-ai-mcp`](apps/craft-ai-mcp) | `artcraft-launcher-mcp` | Optional local stdio MCP gateway (`craft-ai-mcp.exe`). |
| [`apps/artcraft-launcher-web`](apps/artcraft-launcher-web) | `artcraft-launcher-web` | WebAssembly catalog preview target. |

</details>

<details>
<summary><strong>Build and verify on Windows</strong> · Rust 1.95+ (edition 2024)</summary>

Run these commands in PowerShell from the repository root:

```powershell
.\packaging\windows\check-icons.ps1
cargo check --locked
cargo build --release --locked -p artcraft-launcher -p artcraft-launcher-helper -p artcraft-launcher-mcp --target x86_64-pc-windows-msvc
```

The desktop executable is built as `target/x86_64-pc-windows-msvc/release/artcraft-launcher.exe` (packaged as `pwds-strike-launcher.exe` by `packaging/windows/package.ps1` and `.github/workflows/release-windows.yml`). Place it inside your suite folder (e.g. `apps/PWDS-Strike-Launcher/pwds-strike-launcher.exe`) so sibling `<AppName>\<AppName>.exe` builds are discovered automatically.

</details>

## Attribution, Scope & Packaging

- **Upstream Foundation:** Built on [`storytold/craft-launcher`](https://github.com/storytold/craft-launcher) (`10dec94b65ab8c09909cb20f71c106be2e58e64c`, `v0.21.3`), `craft-libs`, `craft-ai-integrations`, `egui`, and `winit`. See [ATTRIBUTION.md](ATTRIBUTION.md), [NOTICE](NOTICE), [LICENSE-MIT](LICENSE-MIT), and [LICENSE-APACHE](LICENSE-APACHE) for complete provenance and license notices.
- **Security & Storage Boundaries:** See [SOURCE_SCOPE.md](SOURCE_SCOPE.md) and [PROJECT.md](PROJECT.md) for offline catalog guarantees, disabled upstream ArtCraft feeds/self-updates, `%APPDATA%\PWDS-Strike-Launcher` isolation, and portable mode rules.
- **Release Packaging:** Official Windows x64 builds are produced by [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) with WiX v5 MSI validation, `build-manifest.json`, `SHA256SUMS.txt`, and optional Azure Artifact Signing verification.
