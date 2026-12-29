//! End-to-end desktop binary smoke test for PWDS Strike Launcher.
//!
//! Launches the compiled `artcraft-launcher` binary in an isolated temporary profile directory:
//! 1. Verifies `--version` prints `pwds-strike-launcher <version>` and exits 0.
//! 2. Verifies `--mock-state docs/mock-state.json --mock-route /apps?theme=dark&view=medium --mock-capture <png>`
//!    completes a real native wgpu/egui render pass with zero panics and writes a valid non-blank 1440x900 PNG.

use std::path::PathBuf;
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn e2e_cold_launch_version_and_isolated_mock_capture() {
    let bin = PathBuf::from(env!("CARGO_BIN_EXE_artcraft-launcher"));
    let temp = tempfile::tempdir().expect("isolated temp dir");

    // 1. Cold launch --version check in isolated environment.
    let ver_out = Command::new(&bin)
        .arg("--version")
        .env("APPDATA", temp.path().join("appdata"))
        .env("LOCALAPPDATA", temp.path().join("localappdata"))
        .output()
        .expect("spawn artcraft-launcher --version");
    assert_eq!(ver_out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&ver_out.stderr));
    let stdout = String::from_utf8_lossy(&ver_out.stdout);
    assert_eq!(stdout, format!("pwds-strike-launcher {}\n", env!("CARGO_PKG_VERSION")));

    // 2. Real native wgpu/egui render capture on PWDS 27-app Strike mock fixture.
    let mock_state = repo_root().join("docs").join("mock-state.json");
    assert!(mock_state.is_file(), "missing mock-state fixture at {}", mock_state.display());
    let out_png = temp.path().join("smoke-dark-grid.png");

    let cap_out = Command::new(&bin)
        .args([
            "--mock-state",
            mock_state.to_str().expect("utf8 mock_state"),
            "--mock-route",
            "/apps?theme=dark&view=medium",
            "--mock-capture",
            out_png.to_str().expect("utf8 out_png"),
        ])
        .env("APPDATA", temp.path().join("appdata"))
        .env("LOCALAPPDATA", temp.path().join("localappdata"))
        .output()
        .expect("spawn artcraft-launcher --mock-capture");

    let stderr = String::from_utf8_lossy(&cap_out.stderr);
    assert_eq!(cap_out.status.code(), Some(0), "mock capture failed:\n{stderr}");
    assert!(!stderr.contains("panicked"), "panic recorded during capture:\n{stderr}");
    assert!(out_png.is_file(), "capture PNG was not written");

    let img = image::open(&out_png).expect("decode captured PNG").to_rgba8();
    assert_eq!(img.dimensions(), (1440, 900), "expected 1440x900 desktop capture");

    // Verify rendered image is not blank: measure pixel diversity across header + main grid.
    let mut non_bg_pixels = 0usize;
    let bg = *img.get_pixel(10, 10);
    for y in (0..900).step_by(6) {
        for x in (0..1440).step_by(6) {
            let p = *img.get_pixel(x, y);
            let diff = p[0].abs_diff(bg[0]) as u32 + p[1].abs_diff(bg[1]) as u32 + p[2].abs_diff(bg[2]) as u32;
            if diff > 24 {
                non_bg_pixels += 1;
            }
        }
    }
    assert!(non_bg_pixels > 500, "rendered capture appears blank ({non_bg_pixels} contrasting samples)");
}
