//! The Craft App Suite: bundled data with a signed hosted startup snapshot.
//!
//! The list is data so a later version can fetch it from an API; [`SUITE`] is the built-in copy.
//!
//! Text here is English, the source the UI translates from: each `tagline` has a catalog row
//! keyed by the app id (`tr_ctx(app.id, app.tagline)` in `ui-egui`).

/// Who makes an app. Official apps live under [`GITHUB_OWNER`]; a community app is maintained
/// outside ArtCraft and is labelled as such wherever it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppKind {
    Official,
    Community,
}

/// One app in the suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CraftApp {
    /// Machine name: repo, binary, package and asset stem (`photocraft`).
    pub id: &'static str,
    /// Display name (`PhotoCraft`).
    pub name: &'static str,
    /// What it's for, in a few words (English; the UI translates it by app id).
    pub tagline: &'static str,
    /// Brand colour (sRGB), for surfaces: getartcraft.com's `--app`.
    pub color: [u8; 3],
    /// The brand colour for text on a light background (the site's light `--app-ink`).
    pub ink_light: [u8; 3],
    /// The brand colour for text on a dark background (the site's dark `--app-ink`).
    pub ink_dark: [u8; 3],
    /// GitHub `owner/repo`.
    pub repo: &'static str,
    /// The repo's `owner/repo` before its owner was renamed, asked whenever `repo` has no release, so
    /// the launcher works on either side of the rename (MailCraft: `UCS-Care-Group` became `UCSLabs`).
    // lean: one former name; drop it once the old name stops redirecting (storytold/craft-launcher#1593).
    pub former_repo: Option<&'static str>,
    /// Older names its release assets may carry (`PdfCraft` shipped as `PrintCraft` until 0.2.1).
    pub former_ids: &'static [&'static str],
    /// Older display names its installers registered (`PdfCraft`'s MSI said `PrintCraft` until 0.2.1).
    pub former_names: &'static [&'static str],
    /// The `.app` bundle stem on macOS when it differs from `name` (`ArtCraft` for `ArtCraft Studio`).
    pub mac_bundle_name: Option<&'static str>,
    pub kind: AppKind,
    /// Who publishes it, as the card's byline shows it (`ArtCraft`, `Tangency Labs`).
    pub publisher: &'static str,
    /// The publisher its Windows installer names, when it isn't ArtCraft's (`Learning Machines LLC`).
    pub msi_publisher: Option<&'static str>,
    /// The bundle id when it isn't `ai.storyteller.<id>` (a community app brings its own).
    pub bundle: Option<&'static str>,
    /// Older bundle ids its Flatpak shipped under (`SolidCraft` was `ai.storyteller.solidcraft`).
    pub former_bundles: &'static [&'static str],
    /// Its website, when it isn't a page on getartcraft.com (a community app has its own).
    pub site: Option<&'static str>,
    /// The Apple Developer team whose Developer ID signature its macOS build must carry. `None`
    /// while those builds carry no signature the launcher can check: it then opens a copy that's
    /// there and links to the releases, but installs nothing.
    pub mac_team: Option<&'static str>,
}

impl CraftApp {
    /// This app has a separate Nightly destination on every host, even where installation refuses.
    /// Every official Craft App in the signed catalog uses the separate Nightly channel; community
    /// apps and the launcher itself keep the ordinary version picker.
    pub fn has_separate_nightly_channel(&self) -> bool {
        self.kind == AppKind::Official && self.id != LAUNCHER_ID
    }

    /// `com.pwds.<id>`: macOS bundle id, Flatpak id and Linux desktop-file id.
    pub fn bundle_id(&self) -> String {
        self.bundle.map_or_else(|| format!("com.pwds.{}", self.id), str::to_string)
    }

    pub fn releases_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }

    pub fn repo_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }

    /// The app's website: its custom site or GitHub repository page.
    pub fn website(&self) -> String {
        self.site.map_or_else(|| format!("https://github.com/{}", self.repo), str::to_string)
    }

    /// Whether the launcher installs this app from a `kind` package.
    pub fn installs(&self, kind: crate::PackageKind) -> bool {
        kind != crate::PackageKind::Dmg || self.mac_team.is_some()
    }

    /// Whether this app runs on the given operating system.
    pub fn runs_on(&self, os: crate::Os) -> bool {
        match os {
            crate::Os::FreeBsd => self.id != "artcraft",
            _ => true,
        }
    }

    /// Bundle ids this app may be installed under, current first.
    pub fn bundle_ids(&self) -> impl Iterator<Item = String> + '_ {
        std::iter::once(self.bundle_id()).chain(self.former_bundles.iter().map(ToString::to_string))
    }

    /// Asset stems this app's releases may use, current first.
    pub fn stems(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.id).chain(self.former_ids.iter().copied())
    }

    /// Display names this app's installers may have registered, current first.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        std::iter::once(self.name).chain(self.former_names.iter().copied())
    }

    /// The primary `.app` bundle stem on macOS (`ArtCraft` or `PhotoCraft`).
    pub fn mac_bundle_name(&self) -> &'static str {
        self.mac_bundle_name.unwrap_or(self.name)
    }

    /// Bundle stems a macOS `.app` may carry (`ArtCraft` and `ArtCraft Studio`), release name first.
    pub fn mac_bundle_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        let primary = self.mac_bundle_name();
        std::iter::once(primary)
            .chain(std::iter::once(self.name).filter(move |&n| n != primary))
            .chain(self.former_names.iter().copied().filter(move |&n| n != primary && n != self.name))
    }

    pub fn by_id(id: &str) -> Option<&'static CraftApp> {
        crate::hosted_catalog::apps().iter().find(|a| a.id == id)
    }
}

const fn app(
    id: &'static str,
    name: &'static str,
    tagline: &'static str,
    [color, ink_light, ink_dark]: [[u8; 3]; 3],
    repo: &'static str,
) -> CraftApp {
    CraftApp {
        id,
        name,
        tagline,
        color,
        ink_light,
        ink_dark,
        repo,
        former_repo: None,
        former_ids: &[],
        former_names: &[],
        mac_bundle_name: None,
        kind: AppKind::Official,
        publisher: "PWDS",
        msi_publisher: Some("PWDS"),
        bundle: None,
        former_bundles: &[],
        site: None,
        mac_team: None,
    }
}

// The bundled suite, in website display order, then the approved community apps.
include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// Retained for compatibility with upstream macOS verification helpers.
pub const ARTCRAFT_TEAM_ID: &str = "DJ6XS33FX8";

/// PWDS Strike Suite homepage.
pub const WEBSITE_URL: &str = "https://github.com/Gerbzz/PWDS-Strike-Launcher";
/// The GitHub account every official PWDS Strike app repository lives under.
pub const GITHUB_OWNER: &str = "Gerbzz";
/// PWDS Strike Suite on GitHub.
pub const GITHUB_URL: &str = "https://github.com/Gerbzz";
/// Social links (none configured for PWDS Strike Launcher).
pub const SOCIAL: [(&str, &str); 0] = [];

/// Community link fallback (points to the PWDS Strike Launcher repository).
pub const DISCORD_URL: &str = "https://github.com/Gerbzz/PWDS-Strike-Launcher";
/// Deep link placeholder (disabled for PWDS Strike Launcher).
pub const DISCORD_APP_URL: &str = "https://github.com/Gerbzz/PWDS-Strike-Launcher";

/// PWDS Strike Launcher itself. Not part of [`SUITE`].
pub const LAUNCHER: CraftApp = app(
    "pwds-strike-launcher",
    "PWDS Strike Launcher",
    "Installs, updates, and launches the PWDS Strike Suite",
    [[0xf9, 0x73, 0x16], [0xc2, 0x41, 0x0c], [0xfd, 0xba, 0x74]],
    "Gerbzz/PWDS-Strike-Launcher",
);

/// The launcher's own repository.
pub const LAUNCHER_REPO: &str = "Gerbzz/PWDS-Strike-Launcher";
/// The launcher's own asset stem.
pub const LAUNCHER_ID: &str = "pwds-strike-launcher";

include!(concat!(env!("OUT_DIR"), "/app_icons.rs"));

/// A Craft App's 128 px icon (PNG), fetched from the signed hosted catalog (or build-time cache):
/// the UI draws it, and the Linux install puts it in the desktop menu.
pub fn app_icon_png(id: &str) -> Option<&'static [u8]> {
    if let Some(icon) = crate::hosted_catalog::icon(id) {
        return Some(icon);
    }
    bundled_app_icon_png(id)
}

/// A Craft App's darkened Developer Build icon (PNG), fetched from the signed hosted catalog
/// (or build-time cache): used on the Developer Builds page.
pub fn nightly_icon_png(id: &str) -> Option<&'static [u8]> {
    if let Some(icon) = crate::hosted_catalog::nightly_icon(id) {
        return Some(icon);
    }
    bundled_nightly_icon_png(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_has_its_icon() {
        for app in &SUITE {
            let png = app_icon_png(app.id).unwrap_or_else(|| panic!("no icon for {}", app.id));
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{} icon isn't a PNG", app.id);
        }
        assert!(app_icon_png("notacraft").is_none());
    }

    #[test]
    fn every_official_app_has_a_distinct_nightly_icon() {
        for app in SUITE.iter().filter(|app| app.kind == AppKind::Official) {
            let nightly = nightly_icon_png(app.id).unwrap_or_else(|| panic!("no nightly icon for {}", app.id));
            assert!(nightly.starts_with(b"\x89PNG\r\n\x1a\n"), "{} nightly icon isn't a PNG", app.id);
            let stable = app_icon_png(app.id).unwrap_or_else(|| panic!("no stable icon for {}", app.id));
            assert!(nightly != stable, "{} nightly icon must differ from its stable icon", app.id);
        }
        assert!(nightly_icon_png("notacraft").is_none());
    }

    /// Every catalog entry must have a distinct lookup key and valid PWDS Strike metadata.
    #[test]
    fn suite_has_unique_ids() {
        assert_eq!(SUITE.len(), 26, "expected 26 PWDS Strike apps in SUITE, got {}", SUITE.len());
        let mut ids: Vec<_> = SUITE.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), SUITE.len());
        for a in &SUITE {
            assert_eq!(a.name.to_lowercase().replace(' ', "-"), a.id);
            assert_eq!(a.kind, AppKind::Official, "{} must be official", a.id);
            assert!(a.repo.starts_with("Gerbzz/"), "{} must point to Gerbzz/* (got {})", a.id, a.repo);
            assert_eq!(a.publisher, "PWDS");
            assert_eq!(a.msi_publisher, Some("PWDS"));
            assert_eq!(a.bundle_id(), format!("com.pwds.{}", a.id));
        }
    }

    #[test]
    fn filmstrike_and_modelstrike_keep_rename_aliases() {
        let film = CraftApp::by_id("filmstrike").unwrap();
        assert_eq!(film.repo, "Gerbzz/FilmStrike");
        assert_eq!(film.former_repo, Some("Gerbzz/ClipStrike"));
        assert_eq!(film.stems().collect::<Vec<_>>(), ["filmstrike", "clipstrike", "filmcraft"]);
        assert_eq!(film.names().collect::<Vec<_>>(), ["FilmStrike", "ClipStrike"]);

        let model = CraftApp::by_id("modelstrike").unwrap();
        assert_eq!(model.repo, "Gerbzz/ModelStrike");
        assert_eq!(model.stems().collect::<Vec<_>>(), ["modelstrike", "blendstrike", "modelstrike-ui"]);
        assert_eq!(model.names().collect::<Vec<_>>(), ["ModelStrike", "BlendStrike"]);
        assert!(!LAUNCHER.has_separate_nightly_channel());
    }

    #[test]
    fn launcher_identity_points_to_pwds_repo() {
        assert_eq!(LAUNCHER.id, "pwds-strike-launcher");
        assert_eq!(LAUNCHER.name, "PWDS Strike Launcher");
        assert_eq!(LAUNCHER.repo, "Gerbzz/PWDS-Strike-Launcher");
        assert_eq!(GITHUB_OWNER, "Gerbzz");
    }
}
