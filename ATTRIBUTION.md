# Attribution & Third-Party Notices

**PWDS Strike Launcher** is published by **PWDS (Pro Web Dev Solutions)** and built on the open-source **ArtCraft Launcher** Rust/egui desktop foundation (`storytold/craft-launcher`), licensed under `MIT OR Apache-2.0`.

## Upstream Foundation

| Component | Upstream Repository | Pinned Commit / Version | License |
| --- | --- | --- | --- |
| Craft Launcher | `https://github.com/storytold/craft-launcher` | `10dec94b65ab8c09909cb20f71c106be2e58e64c` (`v0.21.3`) | `MIT OR Apache-2.0` |
| `craft-libs` (`craft-ui`, `craft-theme`, `craft-host`, `craft-window`, `craft-font-manager`, `craft-flags`, `craft-nightly`, `craft-update`) | `https://github.com/storytold/craft-libs` | `90305da643fad5c4547b8dcf152bb1ea4b051d7a` | `MIT OR Apache-2.0` |
| `craft-ai-integrations` (`craft-ai-agents`, `craft-ai-core`) | `https://github.com/storytold/craft-ai-integrations` | `0d76ea02a06299a5a6eee1993863fbcafe9c2cc3` | `MIT OR Apache-2.0` |
| `egui` / `eframe` fork | `https://github.com/storytold/egui` | `327a96f97134fe6b677b902a02534d4583043c4c` (`0.37`) | `MIT OR Apache-2.0` |
| `winit` fork | `https://github.com/storytold/winit` | `60d49bec0ab21a0f085dd0f89587771d42fdeda4` | `Apache-2.0` |

## Brand & Trademark Separation

- All upstream ArtCraft trademarks, wordmarks, logos (`docs/brand/`), app icons (`assets/app-icon/`, `assets/nightly-icons/`), logo parts (`assets/logo-parts/`), CI workflows (`.github/workflows/`), and upstream agent files (`AGENTS.md`, `CLAUDE.md`) have been removed.
- PWDS Strike Launcher uses PWDS first-party branding (`assets/branding/PWDS-logo.png`, `assets/branding/PWDS-logo-orange.svg`, `assets/branding/pwds-strike-launcher.ico`, and the 26 Strike app icons under `assets/branding/app-icons/` and `assets/branding/nightly-icons/`).
- Upstream `getartcraft.com` hosted catalog fetches, announcement fetches, and self-update checks are disabled.
- Upstream license texts (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`) and bundled open-source font/icon licenses (`assets/fonts/OFL-*.txt`, `assets/ui-icons/README.md`, `crates/ui-egui/LICENSE-tabler-icons.txt`) are preserved intact.
