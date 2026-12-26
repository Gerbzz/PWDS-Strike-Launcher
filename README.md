<p align="center">
  <img src="assets/branding/PWDS-logo.png" alt="PWDS publisher mark" width="120">
</p>
<p align="center"><strong>Published by PWDS</strong></p>
<h1 align="center">PWDS Strike Launcher</h1>

The native Rust/egui suite launcher for all **27 PWDS Strike applications**. Built on the Craft Launcher foundation (`storytold/craft-launcher` @ `10dec94b`, `egui 0.37` + `craft-libs`), rebranded for PWDS with an offline 27-app Strike catalog, isolated `%APPDATA%\PWDS-Strike-Launcher` storage, disabled upstream ArtCraft feeds/self-updates, and automatic local suite binary detection.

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

## Building from Source

Requires Rust `1.95+` (edition 2024):

```sh
cargo check --locked
cargo build --release --locked -p artcraft-launcher
```

The release executable is built as `target/release/artcraft-launcher.exe` (rename or copy as `pwds-strike-launcher.exe` into your suite folder, e.g. `apps/PWDS-Strike-Launcher/pwds-strike-launcher.exe`, so sibling `<AppName>\<AppName>.exe` builds are discovered automatically).

## Attribution & Scope

See [ATTRIBUTION.md](ATTRIBUTION.md) for upstream `storytold/craft-launcher` provenance and [SOURCE_SCOPE.md](SOURCE_SCOPE.md) for security and storage boundaries.
