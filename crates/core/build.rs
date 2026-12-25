#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use std::error::Error;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::{env, fs};

use serde::Deserialize;

#[derive(Deserialize)]
struct Manifest {
    apps: Vec<App>,
}

#[derive(Deserialize)]
struct App {
    id: String,
    name: String,
    tagline: String,
    color: [u8; 3],
    ink_light: [u8; 3],
    ink_dark: [u8; 3],
    repo: String,
    former_repo: Option<String>,
    #[serde(default)]
    former_ids: Vec<String>,
    #[serde(default)]
    former_names: Vec<String>,
    kind: String,
    publisher: String,
    msi_publisher: Option<String>,
    bundle: Option<String>,
    #[serde(default)]
    former_bundles: Vec<String>,
    site: Option<String>,
    mac_team: Option<String>,
    mac_bundle_name: Option<String>,
    details: Option<Details>,
}

#[derive(Deserialize)]
struct Details {
    headline: String,
    about: String,
    platforms: String,
    #[serde(default)]
    features: Vec<Feature>,
    #[serde(default)]
    shots: Vec<Shot>,
}

#[derive(Deserialize)]
struct Feature {
    title: String,
    text: String,
}

#[derive(Deserialize)]
struct Shot {
    key: String,
    caption: String,
}

fn optional(s: &Option<String>) -> String {
    s.as_ref().map_or_else(|| "None".to_owned(), |v| format!("Some({v:?})"))
}

fn slice(items: &[String]) -> String {
    format!("&{items:?}")
}

fn main() -> Result<(), Box<dyn Error>> {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("CARGO_MANIFEST_DIR missing")?);
    let repo_root = manifest_dir.join("../..");
    let branding_dir = repo_root.join("assets/branding");
    let catalog_path = branding_dir.join("strike-catalog.toml");
    let app_icons_dir = branding_dir.join("app-icons");
    let nightly_icons_dir = branding_dir.join("nightly-icons");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", catalog_path.display());

    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR missing")?);
    let catalog_bytes = fs::read(&catalog_path)?;
    let catalog_text = std::str::from_utf8(&catalog_bytes)?;
    let manifest: Manifest = toml::from_str(catalog_text)?;

    fs::write(out.join("catalog.toml"), &catalog_bytes)?;
    fs::write(out.join("catalog.toml.sig"), b"")?;

    let out_icons = out.join("app-icons");
    fs::create_dir_all(&out_icons)?;
    let out_nightly_icons = out.join("nightly-icons");
    fs::create_dir_all(&out_nightly_icons)?;

    let installer_apps = manifest.apps.iter().filter(|app| app.kind == "official").map(|app| app.id.as_str()).collect::<Vec<_>>().join("\n");
    fs::write(out.join("installer-apps.txt"), installer_apps)?;

    let mut apps = format!("pub const SUITE: [CraftApp; {}] = [\n", manifest.apps.len());
    let count = manifest.apps.iter().filter(|a| a.details.is_some()).count();
    let mut details = format!("pub const DETAILS: [AppDetails; {count}] = [\n");
    let mut icons = String::from("fn bundled_app_icon_png(id: &str) -> Option<&'static [u8]> {\n    Some(match id {\n");
    let mut nightly_icons = String::from("fn bundled_nightly_icon_png(id: &str) -> Option<&'static [u8]> {\n    Some(match id {\n");

    for app in &manifest.apps {
        let kind = match app.kind.as_str() {
            "official" => "Official",
            "community" => "Community",
            _ => return Err(format!("unknown app kind for {}", app.id).into()),
        };
        let icon_file = format!("{}.png", app.id);
        let src_icon = app_icons_dir.join(&icon_file);
        println!("cargo:rerun-if-changed={}", src_icon.display());
        let icon_bytes = fs::read(&src_icon)?;
        fs::write(out_icons.join(&icon_file), &icon_bytes)?;
        writeln!(icons, "        {:?} => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/app-icons/{icon_file}\")),", app.id)?;

        let src_nightly = nightly_icons_dir.join(&icon_file);
        if src_nightly.is_file() {
            println!("cargo:rerun-if-changed={}", src_nightly.display());
            let nightly_bytes = fs::read(&src_nightly)?;
            fs::write(out_nightly_icons.join(&icon_file), &nightly_bytes)?;
            writeln!(nightly_icons, "        {:?} => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/nightly-icons/{icon_file}\")),", app.id)?;
        }

        writeln!(
            apps,
            "CraftApp {{ id: {:?}, name: {:?}, tagline: {:?}, color: {:?}, ink_light: {:?}, ink_dark: {:?}, repo: {:?}, former_repo: {}, former_ids: {}, former_names: {}, kind: AppKind::{kind}, publisher: {:?}, msi_publisher: {}, bundle: {}, former_bundles: {}, site: {}, mac_team: {}, mac_bundle_name: {} }},",
            app.id,
            app.name,
            app.tagline,
            app.color,
            app.ink_light,
            app.ink_dark,
            app.repo,
            optional(&app.former_repo),
            slice(&app.former_ids),
            slice(&app.former_names),
            app.publisher,
            optional(&app.msi_publisher),
            optional(&app.bundle),
            slice(&app.former_bundles),
            optional(&app.site),
            optional(&app.mac_team),
            optional(&app.mac_bundle_name)
        )?;
        if let Some(d) = &app.details {
            write!(
                details,
                "AppDetails {{ id: {:?}, headline: {:?}, about: {:?}, platforms: {:?}, features: &[",
                app.id, d.headline, d.about, d.platforms
            )?;
            for f in &d.features {
                write!(details, "feature({:?}, {:?}),", f.title, f.text)?;
            }
            write!(details, "], shots: &[")?;
            for s in &d.shots {
                write!(details, "shot({:?}, {:?}),", s.key, s.caption)?;
            }
            writeln!(details, "] }},")?;
        }
    }

    let launcher_icon = app_icons_dir.join("pwds-strike-launcher.png");
    if launcher_icon.is_file() {
        println!("cargo:rerun-if-changed={}", launcher_icon.display());
        fs::write(out_icons.join("pwds-strike-launcher.png"), fs::read(&launcher_icon)?)?;
        writeln!(icons, "        \"pwds-strike-launcher\" => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/app-icons/pwds-strike-launcher.png\")),")?;
    }
    let launcher_nightly = nightly_icons_dir.join("pwds-strike-launcher.png");
    if launcher_nightly.is_file() {
        println!("cargo:rerun-if-changed={}", launcher_nightly.display());
        fs::write(out_nightly_icons.join("pwds-strike-launcher.png"), fs::read(&launcher_nightly)?)?;
        writeln!(
            nightly_icons,
            "        \"pwds-strike-launcher\" => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/nightly-icons/pwds-strike-launcher.png\")),"
        )?;
    }

    apps.push_str("];\n");
    details.push_str("];\n");
    icons.push_str("        _ => return None,\n    })\n}\n\n");
    nightly_icons.push_str("        _ => return None,\n    })\n}\n");
    icons.push_str(&nightly_icons);

    fs::write(out.join("catalog.rs"), apps)?;
    fs::write(out.join("details.rs"), details)?;
    fs::write(out.join("app_icons.rs"), icons)?;
    Ok(())
}
