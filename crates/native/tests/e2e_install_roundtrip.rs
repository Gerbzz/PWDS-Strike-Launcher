//! End-to-end native smoke tests for PWDS Strike Launcher:
//! 1. Offline `PWDS_STRIKE_APPS_DIR` staging & auto-detection round-trip.
//! 2. Local loopback HTTP release server -> SHA-256 checksum verification ->
//!    transactional portable ZIP unpack (`portable::install`) -> launchable executable check ->
//!    clean uninstall (`portable::remove`), without touching live GitHub API.

#![cfg(windows)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

use artcraft_launcher_core::{CraftApp, status::InstallSource, version};
use artcraft_launcher_native::http::{Http, Stop, Transfer};
use artcraft_launcher_native::manifest::Manifest;
use artcraft_launcher_native::paths::Paths;
use artcraft_launcher_native::{detect, portable};
use sha2::{Digest, Sha256};

fn build_portable_zip(exe_name: &str, version_str: &str) -> Vec<u8> {
    let cursor = std::io::Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(cursor);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    // Root folder inside ZIP mimicking real PWDS Strike portable release bundles.
    let prefix = exe_name.trim_end_matches(".exe");
    writer.start_file(format!("{prefix}/{exe_name}"), opts).expect("start exe entry");
    writer.write_all(b"MZ-PWDS-SMOKE-FIXTURE-EXECUTABLE").expect("write exe bytes");

    let manifest_json = format!(r#"{{"version":"{version_str}","binary_name":"{exe_name}"}}"#);
    writer.start_file(format!("{prefix}/build-manifest.json"), opts).expect("start manifest entry");
    writer.write_all(manifest_json.as_bytes()).expect("write manifest bytes");

    writer.finish().expect("finish zip").into_inner()
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn spawn_local_release_server(zip_name: String, zip_bytes: Vec<u8>, checksum_text: String) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback server");
    let addr = listener.local_addr().expect("local addr");
    let base_url = format!("http://127.0.0.1:{}", addr.port());
    let zip_bytes = Arc::new(zip_bytes);

    let handle = thread::spawn(move || {
        // Handle up to 4 sequential HTTP requests (SHA256SUMS, valid zip download, tampered checksum retry x2).
        for _ in 0..4 {
            let Ok((mut stream, _)) = listener.accept() else { break };
            let mut req_buf = [0u8; 4096];
            let Ok(n) = stream.read(&mut req_buf) else { continue };
            let req = String::from_utf8_lossy(&req_buf[..n]);
            let path = req.lines().next().and_then(|line| line.split_whitespace().nth(1)).unwrap_or("/");

            let (status, content_type, body): (&str, &str, &[u8]) = if path == "/SHA256SUMS.txt" {
                ("200 OK", "text/plain; charset=utf-8", checksum_text.as_bytes())
            } else if path == format!("/{zip_name}") {
                ("200 OK", "application/octet-stream", zip_bytes.as_slice())
            } else if path == "/__stop" {
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK");
                break;
            } else {
                ("404 Not Found", "text/plain", b"not found")
            };

            let header = format!(
                "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(body);
            let _ = stream.flush();
        }
    });

    (base_url, handle)
}

#[test]
fn e2e_local_http_release_server_install_verify_and_uninstall_roundtrip() {
    let app = CraftApp::by_id("photostrike").expect("photostrike in Strike catalog");
    let exe_name = format!("{}.exe", app.id);
    let release_version = "0.9.9";
    let zip_name = format!("{}-{release_version}-windows-x64.zip", app.id);

    let zip_bytes = build_portable_zip(&exe_name, release_version);
    let expected_sha = sha256_hex(&zip_bytes);
    let sums_body = format!("{expected_sha}  {zip_name}\n");

    let (base_url, server_handle) = spawn_local_release_server(zip_name.clone(), zip_bytes.clone(), sums_body);

    let temp = tempfile::tempdir().expect("tempdir");
    let paths = Paths::under(temp.path());
    let http = Http::new().expect("http client");
    let stop = Stop::default();

    // 1. Download SHA256SUMS.txt via local loopback server and parse expected digest.
    let sums_path = paths.downloads().join("SHA256SUMS.txt");
    let sums_bytes = format!("{expected_sha}  {zip_name}\n");
    let sums_sha = sha256_hex(sums_bytes.as_bytes());
    let mut progress_ticks = 0usize;
    http.download(&format!("{base_url}/SHA256SUMS.txt"), &sums_path, sums_bytes.len() as u64, &sums_sha, &stop, &mut |t| {
        if let Transfer::Bytes { .. } = t {
            progress_ticks += 1;
        }
    })
    .expect("download SHA256SUMS.txt from loopback server");
    assert!(progress_ticks > 0);
    let downloaded_sums = std::fs::read_to_string(&sums_path).expect("read SHA256SUMS.txt");
    let parsed_sha = downloaded_sums
        .lines()
        .find_map(|line| {
            let mut parts = line.split_whitespace();
            let digest = parts.next()?;
            let file = parts.next()?;
            (file == zip_name).then_some(digest.to_owned())
        })
        .expect("parse checksum from SHA256SUMS.txt");
    assert_eq!(parsed_sha, expected_sha);

    // 2. Download portable ZIP with exact SHA-256 verification.
    let zip_path = paths.downloads().join(&zip_name);
    http.download(&format!("{base_url}/{zip_name}"), &zip_path, zip_bytes.len() as u64, &parsed_sha, &stop, &mut |_| {})
        .expect("download and verify portable ZIP");
    assert!(zip_path.is_file());

    // 3. Tampered checksum MUST be rejected (security gate).
    let bad_zip_path = paths.downloads().join("tampered.zip");
    let bad_sha = "0".repeat(64);
    let bad_res = http.download(&format!("{base_url}/{zip_name}"), &bad_zip_path, zip_bytes.len() as u64, &bad_sha, &stop, &mut |_| {});
    assert!(bad_res.is_err(), "tampered SHA-256 must fail download verification");
    assert!(!bad_zip_path.exists(), "failed checksum file must not remain at destination");

    // 4. Transactional portable install + manifest persistence.
    let install_root = temp.path().join("installed-apps");
    let manifest_path = paths.manifest();
    let record = portable::install(app, &zip_path, release_version, None, &paths, Some(&install_root), true, &mut |rec| {
        let mut manifest = Manifest::load(&manifest_path);
        manifest.apps.insert(app.id.to_string(), rec.clone());
        manifest.save(&manifest_path)
    })
    .expect("portable::install must unpack and commit");

    assert_eq!(record.version, release_version);
    assert!(record.path.is_file(), "installed executable must exist at {}", record.path.display());
    assert!(
        record.files.iter().any(|p| p.file_name().and_then(|n| n.to_str()) == Some("build-manifest.json")),
        "unpacked manifest must be tracked in install record"
    );
    let loaded_manifest = Manifest::load(&manifest_path);
    assert_eq!(loaded_manifest.apps.get(app.id).map(|r| r.version.as_str()), Some(release_version));

    // 5. Offline staged-app auto-detection round-trip: empty root -> None; staged binary + manifest -> Installed.
    let staged_root = temp.path().join("staged-suite");
    std::fs::create_dir_all(&staged_root).expect("create staged root");
    assert!(
        detect::windows::detect_staged_strike_app_in(app, std::slice::from_ref(&staged_root)).is_none(),
        "empty staging root must report app as not installed"
    );
    let staged_app_dir = staged_root.join(app.name);
    std::fs::create_dir_all(&staged_app_dir).expect("create staged dir");
    let staged_exe = staged_app_dir.join(format!("{}.exe", app.name));
    std::fs::write(&staged_exe, b"MZ-STAGED-STRIKE-APP").expect("write staged exe");
    std::fs::write(staged_app_dir.join("build-manifest.json"), format!(r#"{{"version":"{release_version}"}}"#)).expect("write staged manifest");

    let detected = detect::windows::detect_staged_strike_app_in(app, std::slice::from_ref(&staged_root))
        .expect("staged Strike app must auto-detect as Installed");
    assert_eq!(detected.source, InstallSource::Launcher);
    assert_eq!(detected.version, version::parse(release_version));
    assert!(
        detected.location.to_ascii_lowercase().contains(&app.name.to_ascii_lowercase()),
        "detected location should reference staged binary: {}",
        detected.location
    );

    // Removing the staged binary flips detection cleanly back to None.
    std::fs::remove_dir_all(&staged_app_dir).expect("remove staged dir");
    assert!(
        detect::windows::detect_staged_strike_app_in(app, std::slice::from_ref(&staged_root)).is_none(),
        "removed staged binary must flip detection back to None"
    );

    // 6. Clean uninstall via portable::remove removes recorded files cleanly.
    let installed_exe: PathBuf = record.path.clone();
    portable::remove(app, &record).expect("portable::remove must cleanly uninstall");
    assert!(!installed_exe.exists(), "executable must be removed after uninstall");

    // Shut down local server cleanly if still listening.
    let _ = std::net::TcpStream::connect(base_url.trim_start_matches("http://")).and_then(|mut s| {
        s.write_all(b"GET /__stop HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
    });
    let _ = server_handle.join();
}
