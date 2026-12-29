//! Deterministic end-to-end UI smoke test suite for PWDS Strike Launcher.
//!
//! Verifies all 27 Strike Suite apps, zero dead/fake chrome, live status filtering,
//! search + view cycling + pin/hide + empty-state recovery, app details drawer + modals,
//! Settings persistence + Live Preview interactive controls + keyboard shortcuts,
//! and strict zero-ArtCraft brand hygiene with AccessKit accessibility checking enabled.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use artcraft_launcher_core::protocol::{Backend, Capabilities, Command, Event, JobPhase, LatestRelease, Origin, PausedDownload, Source};
use artcraft_launcher_core::release::{Asset, Release};
use artcraft_launcher_core::status::InstallSource;
use artcraft_launcher_core::{Arch, CraftApp, Installed, Os, Platform, SUITE, version};
use artcraft_launcher_ui_egui::brand::LogoStyle;
use artcraft_launcher_ui_egui::settings::{Filter, IconSize, ViewMode};
use artcraft_launcher_ui_egui::theme::ThemeChoice;
use artcraft_launcher_ui_egui::{Host, LauncherUi, Page, Settings};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

const NOW: i64 = 1_791_500_000;

struct StrikeBackend {
    events: Vec<Event>,
    sent: Rc<RefCell<Vec<Command>>>,
    self_update: bool,
    clock: Rc<Cell<i64>>,
}

impl Backend for StrikeBackend {
    fn send(&mut self, command: Command) {
        self.sent.borrow_mut().push(command);
    }

    fn poll(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities { manage_apps: true, reveal_label: "Show in Explorer", self_update: self.self_update, desktop_shortcuts: true }
    }

    fn platform(&self) -> Option<Platform> {
        Some(Platform { os: Os::Windows, arch: Arch::X64 })
    }

    fn now(&self) -> i64 {
        self.clock.get()
    }
}

struct StrikeHost;
impl Host for StrikeHost {}

fn release_for(app: &CraftApp, ver: &str, at: i64) -> Release {
    let asset_name = format!("{}-{ver}-windows-x64.zip", app.id);
    Release {
        tag: format!("v{ver}"),
        version: version::parse(ver),
        name: format!("{} v{ver}", app.name),
        published_at: Some(at),
        html_url: format!("https://github.com/{}/releases/tag/v{ver}", app.repo),
        notes: format!("## What's Changed\n* Improved {} viewport responsiveness and export pipeline.", app.name),
        prerelease: false,
        assets: vec![Asset {
            name: asset_name.clone(),
            size: 64 << 20,
            url: format!("https://github.com/{}/releases/download/v{ver}/{asset_name}", app.repo),
            sha256: None,
        }],
    }
}

fn strike_events() -> Vec<Event> {
    let mut ev = Vec::new();
    let installed_map = [
        ("photostrike", "0.6.1", "0.6.4"),
        ("filmstrike", "0.5.0", "0.5.3"),
        ("codestrike", "0.4.2", "0.4.2"),
        ("cadstrike", "0.3.8", "0.3.8"),
        ("audiostrike", "0.2.5", "0.2.5"),
    ];

    for (idx, app) in SUITE.iter().enumerate() {
        let latest_ver = installed_map.iter().find(|(id, _, _)| *id == app.id).map_or("0.3.0", |(_, _, latest)| *latest);
        ev.push(Event::Latest {
            app: app.id.into(),
            latest: LatestRelease::Found(release_for(app, latest_ver, NOW - 3600 - idx as i64 * 300)),
            from: Origin::GitHub,
        });

        let installed = installed_map.iter().find(|(id, _, _)| *id == app.id).map(|(_, inst_ver, _)| Installed {
            version: version::parse(inst_ver),
            source: InstallSource::Launcher,
            location: format!(r"C:\Dev\apps\{}\{}.exe", app.name, app.name),
            package: None,
            externally_managed: false,
            origin: None,
            installation: None,
        });
        ev.push(Event::Detected { app: app.id.into(), installed });
    }

    ev.push(Event::Paused { app: "skystrike".into(), download: Some(PausedDownload { done: 38 << 20, total: 100 << 20 }) });
    ev.push(Event::Progress { app: "vectorstrike".into(), phase: JobPhase::Downloading { done: 18 << 20, total: 64 << 20 } });
    ev.push(Event::CheckFinished { at: NOW - 120, source: Source::GitHubApi, rate_limited_until: None });
    ev
}

fn build_harness(theme: egui::Theme, self_update: bool) -> (Harness<'static, Option<LauncherUi>>, Rc<RefCell<Vec<Command>>>) {
    artcraft_launcher_ui_egui::i18n::set_test_lang(artcraft_launcher_ui_egui::i18n::Lang::EN);
    let sent = Rc::new(RefCell::new(Vec::new()));
    let backend_opt: RefCell<Option<Box<dyn Backend>>> = RefCell::new(Some(Box::new(StrikeBackend {
        events: strike_events(),
        sent: sent.clone(),
        self_update,
        clock: Rc::new(Cell::new(NOW)),
    })));
    let choice = if theme == egui::Theme::Dark { ThemeChoice::Dark } else { ThemeChoice::Light };
    let mut harness = egui_kittest::HarnessBuilder::default()
        .with_accessibility_check(true)
        .with_render_cursor(false)
        .with_size(egui::vec2(1440.0, 960.0))
        .with_theme(theme)
        .with_context_setup(move |ctx| {
            artcraft_launcher_ui_egui::framework::install_headless(ctx);
            artcraft_launcher_ui_egui::theme::install_fonts(ctx, None);
            egui_extras::install_image_loaders(ctx);
            artcraft_launcher_ui_egui::theme::apply(ctx, choice);
        })
        .build_ui_state(
            move |ui, state: &mut Option<LauncherUi>| {
                if state.is_none()
                    && let Some(backend) = backend_opt.borrow_mut().take()
                {
                    let settings = Settings { theme: choice, notify: false, ..Settings::default() };
                    let mut launcher = LauncherUi::new(ui.ctx(), backend, settings);
                    launcher.preview_persists_themes();
                    *state = Some(launcher);
                }
                if let Some(launcher) = state.as_mut() {
                    launcher.logic(&ui.ctx().clone(), &mut StrikeHost);
                    launcher.ui(ui, &mut StrikeHost);
                }
            },
            None,
        );
    // Run enough passes for initial fonts gate + backend poll + layout settle.
    harness.run_steps(4);
    (harness, sent)
}

fn collect_all_labels(harness: &Harness<'_, Option<LauncherUi>>) -> Vec<String> {
    let mut out: Vec<String> = harness
        .query_all_by_label_contains("")
        .filter_map(|node| node.accesskit_node().label())
        .collect();
    for node in harness.query_all_by_role(egui::accesskit::Role::Label) {
        if let Some(val) = node.value() {
            out.push(val);
        }
        if let Some(lbl) = node.accesskit_node().label() {
            out.push(lbl);
        }
    }
    out
}

#[test]
fn e2e_strike_catalog_has_all_27_apps_and_zero_dead_chrome() {
    assert_eq!(SUITE.len(), 27, "PWDS Strike catalog must contain all 27 apps");
    let (mut harness, _sent) = build_harness(egui::Theme::Dark, false);

    let labels = collect_all_labels(&harness);
    let joined = labels.join("\n");

    // Zero upstream ArtCraft brand leaks in visible UI.
    assert!(!joined.contains("ArtCraft"), "found upstream 'ArtCraft' leak in UI labels");
    assert!(!joined.contains("ARTCRAFT"), "found upstream 'ARTCRAFT' leak in UI labels");
    assert!(!joined.contains("ThemeCraft"), "found upstream 'ThemeCraft' leak in UI labels");

    // Dead controls removed/hidden: no empty Announcements bell, no dead Community tab.
    assert!(harness.query_by_label("Announcements").is_none(), "empty Announcements bell must stay hidden");
    assert!(harness.query_by_label("Community").is_none(), "dead Community tab must not appear");

    // Live status filter tabs are present with exact counts and respond to clicks.
    use egui::accesskit::Role;
    assert!(harness.query_by_role_and_label(Role::Button, "All 27").is_some(), "expected All 27 tab");
    assert!(harness.query_by_role_and_label(Role::Button, "Installed 5").is_some(), "expected Installed 5 tab");
    assert!(harness.query_by_role_and_label(Role::Button, "Updates 2").is_some(), "expected Updates 2 tab");
    assert!(harness.query_by_role_and_label(Role::Button, "Available 22").is_some(), "expected Available 22 tab");

    // Default catalog groups Installed separately from Available to install.
    assert!(harness.state().as_ref().unwrap().settings.group_not_installed);
    assert!(joined.contains("Available to install"), "expected Installed vs Available separation");

    // Clicking the Updates filter tab narrows cleanly to apps with pending updates (PhotoStrike + FilmStrike).
    harness.get_by_role_and_label(Role::Button, "Updates 2").click();
    harness.run_steps(3);
    assert_eq!(harness.state().as_ref().unwrap().settings.filter, Filter::Updates);
    let updates_labels = collect_all_labels(&harness).join("\n");
    assert!(updates_labels.contains("PhotoStrike"));
    assert!(updates_labels.contains("FilmStrike"));
    assert!(!updates_labels.contains("CodeStrike"));

    // Return to All apps.
    harness.get_by_role_and_label(Role::Button, "All 27").click();
    harness.run_steps(3);
    assert_eq!(harness.state().as_ref().unwrap().settings.filter, Filter::All);
}

#[test]
fn e2e_search_view_cycle_pin_hide_and_empty_state_recovery() {
    let (mut harness, _sent) = build_harness(egui::Theme::Dark, false);

    // Cycle Grid <-> Table view and verify Table shows real Available versions & zero ArtCraft leaks.
    assert_eq!(harness.state().as_ref().unwrap().settings.view, ViewMode::Grid);
    harness.state_mut().as_mut().unwrap().settings.view = ViewMode::Table;
    harness.run_steps(3);
    let table_labels = collect_all_labels(&harness).join("\n");
    assert!(table_labels.contains("PhotoStrike"));
    assert!(table_labels.contains("0.3.0"), "Available rows in Table view must display available version under VERSION column");
    assert!(!table_labels.contains("ArtCraft"), "zero ArtCraft leaks in Table view");

    harness.state_mut().as_mut().unwrap().settings.view = ViewMode::Grid;
    harness.run_steps(3);

    // Pin & unpin round-trip on a real Strike app.
    {
        let ui = harness.state_mut().as_mut().unwrap();
        ui.settings.pin_app("skystrike");
        assert!(ui.settings.is_pinned("skystrike"));
    }
    harness.run_steps(3);
    let pinned_labels = collect_all_labels(&harness).join(" | ");
    assert!(pinned_labels.contains("Pinned"), "expected Pinned heading, got: {pinned_labels}");
    {
        let ui = harness.state_mut().as_mut().unwrap();
        ui.settings.unpin_app("skystrike");
        assert!(!ui.settings.is_pinned("skystrike"));
    }

    // Hide & unhide round-trip.
    {
        let ui = harness.state_mut().as_mut().unwrap();
        ui.settings.hidden.insert("notestrike".into());
    }
    harness.run_steps(3);
    {
        let ui = harness.state_mut().as_mut().unwrap();
        ui.settings.hidden.remove("notestrike");
    }

    // Trigger search with an impossible query via preview route -> verify empty state + Clear filters CTA works.
    let ctx = harness.ctx.clone();
    harness.state_mut().as_mut().unwrap().preview_route(&ctx, "/apps?empty=1").unwrap();
    harness.run_steps(4);
    assert!(harness.query_by_label("No apps match").is_some(), "expected human empty-state heading");
    harness.get_by_label("Clear filters").click();
    harness.run_steps(4);
    assert!(harness.query_by_label("No apps match").is_none(), "Clear filters must recover catalog");
    assert!(collect_all_labels(&harness).join("\n").contains("PhotoStrike"));
}

#[test]
fn e2e_details_drawer_roundtrip_across_strike_apps() {
    let (mut harness, _sent) = build_harness(egui::Theme::Dark, false);
    let ctx = harness.ctx.clone();

    // Open PhotoStrike details drawer via preview route (and verify SkyStrike + FilmStrike resolve cleanly).
    for id in ["photostrike", "filmstrike", "skystrike"] {
        assert!(CraftApp::by_id(id).is_some(), "missing Strike catalog app {id}");
        assert!(artcraft_launcher_core::details::AppDetails::by_id(id).is_some(), "missing details entry {id}");
    }

    harness.state_mut().as_mut().unwrap().preview_route(&ctx, "/apps/photostrike/overview").unwrap();
    harness.run_steps(4);

    let overview_text = collect_all_labels(&harness).join("\n");
    assert!(overview_text.contains("PhotoStrike"), "details drawer must display PhotoStrike");
    // Zero banned numbered eyebrows!
    assert!(!overview_text.contains("01 /"), "banned numbered eyebrow 01 / found");
    assert!(!overview_text.contains("02 /"), "banned numbered eyebrow 02 / found");
    assert!(!overview_text.contains("03 /"), "banned numbered eyebrow 03 / found");
    assert!(!overview_text.contains("ArtCraft"), "upstream ArtCraft copy found in details");

    // Navigate to Release notes and Manage tabs inside the details drawer.
    harness.get_by_label("Release notes").click();
    harness.run_steps(3);
    let notes_labels = collect_all_labels(&harness).join(" | ");
    assert!(notes_labels.contains("viewport responsiveness"), "expected release notes text, got: {notes_labels}");

    harness.get_by_label("Manage").click();
    harness.run_steps(3);
    let manage_text = collect_all_labels(&harness).join("\n");
    assert!(manage_text.contains("PWDS Strike Launcher"), "Details > Manage must show Installed with: PWDS Strike Launcher");
    assert!(!manage_text.contains("ArtCraft"), "Details > Manage must contain zero ArtCraft strings");
    assert!(manage_text.contains("Open") || manage_text.contains("Update") || manage_text.contains("Location"));

    // Escape closes the details drawer cleanly.
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(harness.query_by_label("Release notes").is_none(), "Esc must close app details drawer");
}

#[test]
fn e2e_settings_persistence_live_preview_and_zero_fake_controls() {
    let (mut harness, sent) = build_harness(egui::Theme::Dark, false);

    // Keyboard accelerator Ctrl+, opens Settings.
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Comma);
    harness.run_steps(4);

    // General page: Keyboard shortcuts reference exists, dead "Hide community apps" toggle is hidden.
    let general_text = collect_all_labels(&harness).join(" | ");
    assert!(general_text.contains("Keyboard shortcuts"), "General settings must display Keyboard shortcuts card; got: {general_text}");
    assert!(!general_text.contains("Hide community apps"), "dead Hide community apps switch must not render");
    assert!(!general_text.contains("ArtCraft"), "ArtCraft leak in General settings");

    // Appearance page: Live Preview MUST show real PhotoStrike sample card + working interactive preview buttons.
    harness.get_by_label("Appearance").click();
    harness.run_steps(4);
    let appearance_text = collect_all_labels(&harness).join("\n");
    assert!(appearance_text.contains("Live preview"), "Appearance must show Live preview");
    assert!(appearance_text.contains("PhotoStrike"), "Live preview sample card must render PhotoStrike");
    assert!(
        !appearance_text.contains("Themes saved here are not kept"),
        "native desktop/preview must not leak web-only ephemeral theme banner"
    );
    assert!(!appearance_text.contains("Card gap preview"), "Card gap preview must not appear on Themes subpage");
    assert!(!appearance_text.contains("and Nightly"), "disabled Nightly copy must not appear in Appearance");

    // Verify MCP server key + read-only App access contract (zero 'ArtCraft', zero disabled Change stub).
    assert_eq!(artcraft_launcher_core::mcp_config::SERVER_KEY, "PWDS-Strike");
    assert!(!artcraft_launcher_core::mcp_config::mcp_config(
        artcraft_launcher_core::mcp_config::McpConfigFormat::Json,
        r"C:\PWDS\craft-ai-mcp.exe",
    )
    .contains("ArtCraft"));
    if let Some(mcp_nav) = harness.query_by_label("MCP connections") {
        mcp_nav.click();
        harness.run_steps(4);
        let mcp_text = collect_all_labels(&harness).join("\n");
        assert!(!mcp_text.contains("Changing this comes later"), "dead App access stub must not render");
        assert!(!mcp_text.contains("ArtCraft"), "zero ArtCraft leaks on MCP connections page");
        harness.get_by_label("Appearance").click();
        harness.run_steps(4);
    }

    // Clicking live preview buttons updates live preview state (no longer no-ops!).
    harness.get_by_label("Update all").click();
    harness.run_steps(3);
    assert!(collect_all_labels(&harness).join("\n").contains("Ready to install"), "Update all preview click must show Ready to install");
    harness.get_by_label("Danger").click();
    harness.run_steps(3);
    assert!(
        collect_all_labels(&harness).join("\n").contains("Download interrupted"),
        "Danger preview click must show Download interrupted"
    );
    harness.get_by_label("Secondary").click();
    harness.run_steps(3);
    assert!(collect_all_labels(&harness).join("\n").contains("Downloading"), "Secondary preview click must reset to Downloading");

    // Updates page: shows PWDS Strike Launcher + View releases (no dead Launcher version picker when self_update=false).
    harness.get_by_label("Updates").click();
    harness.run_steps(4);
    let updates_text = collect_all_labels(&harness).join("\n");
    assert!(updates_text.contains("PWDS Strike Launcher"), "Updates must display PWDS Strike Launcher");
    assert!(!updates_text.contains("ArtCraft Launcher"), "Updates must not say ArtCraft Launcher");
    assert!(harness.query_by_label("View releases").is_some(), "Updates must provide working View releases button");
    assert!(harness.query_by_label("Launcher version").is_none(), "dead Launcher version picker must stay hidden when self_update=false");

    // Advanced page: honest read-only System proxy plate (no fake 1-item ComboBox), Nightly hidden on Windows without publisher pin.
    harness.get_by_label("Advanced").click();
    harness.run_steps(4);
    let advanced_text = collect_all_labels(&harness).join("\n");
    assert!(advanced_text.contains("System proxy"), "Advanced must show read-only System proxy plate");
    assert!(!advanced_text.contains("Nightly channel"), "unavailable Nightly channel must stay hidden");
    assert!(!advanced_text.contains("Nightly builds"), "unavailable Nightly builds sidebar row must stay hidden");
    assert!(!advanced_text.contains("Allow MCP connections for Nightly"), "stubbed Nightly MCP toggle must be gone");

    // Close Settings with Escape.
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);

    // Keyboard shortcuts: F5 triggers CheckForUpdates (force), Ctrl+2 switches to Fonts, Ctrl+1 switches back to Apps.
    sent.borrow_mut().clear();
    harness.key_press(egui::Key::F5);
    harness.run_steps(3);
    assert!(
        sent.borrow().iter().any(|c| matches!(c, Command::CheckForUpdates { force: true })),
        "F5 must dispatch Command::CheckForUpdates {{ force: true }}"
    );

    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Num2);
    harness.run_steps(3);
    assert_eq!(harness.state().as_ref().unwrap().page(), Page::Fonts, "Ctrl+2 must switch to Fonts page");

    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Num1);
    harness.run_steps(3);
    assert_eq!(harness.state().as_ref().unwrap().page(), Page::Apps, "Ctrl+1 must switch back to Apps page");

    // Settings persistence round-trip: mutate Theme, Mode, Density, Text scale, Icon size, and LogoStyle and serialize/deserialize cleanly.
    let mut settings = harness.state().as_ref().unwrap().settings.clone();
    settings.theme = ThemeChoice::Light;
    settings.compact_density = true;
    settings.text_scale_pct = Some(110);
    settings.icon_size = IconSize::Large;
    settings.group_not_installed = true;
    let saved = serde_json::to_string(&settings).expect("serialize settings");
    let reloaded: Settings = serde_json::from_str(&saved).expect("deserialize settings");
    assert_eq!(reloaded.theme, ThemeChoice::Light);
    assert!(reloaded.compact_density);
    assert_eq!(reloaded.text_scale_pct, Some(110));
    assert_eq!(reloaded.icon_size, IconSize::Large);
    assert!(reloaded.group_not_installed);

    // Verify all 6 LogoStyle variants round-trip via serde cleanly.
    for style in LogoStyle::ALL {
        let json = serde_json::to_string(&style).expect("serialize LogoStyle");
        let parsed: LogoStyle = serde_json::from_str(&json).expect("deserialize LogoStyle");
        assert_eq!(parsed, style);
    }
}
