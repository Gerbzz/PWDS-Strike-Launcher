//! Per-file SHA-256 inventory receipts, crash-safe uninstall journaling, and rollback support.
//!
//! Ported from PWDS Strike Launcher's original first-party `src/installer.rs` safeguards so
//! launcher-managed app installations retain strict file-level SHA-256 verification, symlink/
//! junction rejection, atomic state swaps, journaled uninstall recovery, and version rollback.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use artcraft_launcher_core::catalog::CraftApp;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tempfile::{Builder, NamedTempFile};

pub const STATE_SCHEMA: u32 = 1;
const MAX_STATE_BYTES: u64 = 1024 * 1024;
const MAX_UNINSTALL_JOURNAL_BYTES: u64 = 2 * 1024 * 1024;

/// One verified file inside a launcher-managed version directory.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledFile {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}

/// Verified installation receipt for one app version.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub app_id: String,
    pub version: String,
    pub platform: String,
    pub arch: String,
    pub entrypoint: String,
    #[serde(default)]
    pub files: Vec<InstalledFile>,
}

/// Persisted active and retained receipts for rollback and verified uninstall.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledState {
    pub schema: u32,
    pub installed: Vec<Receipt>,
    #[serde(default)]
    pub retained: Vec<Receipt>,
}

#[derive(Clone, Deserialize, Serialize)]
struct ParkedVersion {
    receipt: Receipt,
    parked_name: String,
}

#[derive(Deserialize, Serialize)]
struct UninstallJournal {
    schema: u32,
    app_id: String,
    versions: Vec<ParkedVersion>,
}

impl InstalledState {
    pub fn empty() -> Self {
        Self { schema: STATE_SCHEMA, installed: Vec::new(), retained: Vec::new() }
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::empty()),
            Err(e) => return Err(format!("cannot open verified state: {e}")),
        };
        if file.metadata().map_err(|e| e.to_string())?.len() > MAX_STATE_BYTES {
            return Err("verified state exceeds 1 MiB".into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_STATE_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_STATE_BYTES {
            return Err("verified state exceeds 1 MiB".into());
        }
        let state: Self = serde_json::from_slice(&bytes).map_err(|e| format!("invalid verified state: {e}"))?;
        state.validate()?;
        Ok(state)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema != STATE_SCHEMA {
            return Err("unsupported verified-state schema".into());
        }
        let mut ids = HashSet::new();
        for item in &self.installed {
            if !ids.insert(&item.app_id) {
                return Err("duplicate installed app ID".into());
            }
        }
        let mut versions = HashSet::new();
        for item in self.installed.iter().chain(&self.retained) {
            if CraftApp::by_id(&item.app_id).is_none() || !versions.insert((&item.app_id, &item.version)) {
                return Err("unknown or duplicate installed app version".into());
            }
            validate_version(&item.version)?;
            validate_target(&item.platform, &item.arch)?;
            validate_relative_path(&item.entrypoint)?;
            validate_file_list(&item.files)?;
        }
        let serialized = serde_json::to_vec(self).map_err(|e| format!("cannot serialize verified state: {e}"))?;
        if serialized.len() as u64 > MAX_STATE_BYTES {
            return Err("verified state exceeds 1 MiB".into());
        }
        Ok(())
    }

    pub fn receipt(&self, id: &str) -> Option<&Receipt> {
        self.installed.iter().find(|item| item.app_id == id)
    }
}

fn validate_file_list(files: &[InstalledFile]) -> Result<(), String> {
    let mut paths = HashSet::new();
    for file in files {
        validate_relative_path(&file.path)?;
        if !paths.insert(file.path.to_ascii_lowercase()) || file.sha256.len() != 64 || !file.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("invalid installed file inventory".into());
        }
    }
    Ok(())
}

/// Validates a numeric `major.minor.patch` version string.
pub fn validate_version(value: &str) -> Result<(u32, u32, u32), String> {
    let mut parts = value.split('.');
    let major = parse_version_part(parts.next())?;
    let minor = parse_version_part(parts.next())?;
    let patch = parse_version_part(parts.next())?;
    if parts.next().is_some() {
        return Err("version must be numeric major.minor.patch".into());
    }
    Ok((major, minor, patch))
}

fn parse_version_part(part: Option<&str>) -> Result<u32, String> {
    let part = part.ok_or_else(|| "version must be numeric major.minor.patch".to_owned())?;
    if part.is_empty() || (part.len() > 1 && part.starts_with('0')) || !part.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid version component".into());
    }
    part.parse().map_err(|_| "version component out of range".to_owned())
}

fn validate_target(platform: &str, arch: &str) -> Result<(), String> {
    if !matches!(platform, "windows" | "linux" | "macos" | "freebsd") || !matches!(arch, "x86_64" | "aarch64") {
        return Err("unsupported platform or architecture".into());
    }
    Ok(())
}

/// Portable slash-separated relative path check rejecting traversal, drive roots, and reserved
/// Windows device names.
pub fn validate_relative_path(value: &str) -> Result<(), String> {
    if value.is_empty() || value.len() > 240 || value.contains('\\') {
        return Err("unsafe relative path".into());
    }
    for part in value.split('/') {
        let valid_chars = part.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'));
        if part.is_empty() || part == "." || part == ".." || part.ends_with(' ') || part.ends_with('.') || !valid_chars {
            return Err("unsafe relative path".into());
        }
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        if is_reserved_windows_name(&stem) {
            return Err("reserved Windows path component".into());
        }
    }
    Ok(())
}

fn is_reserved_windows_name(stem: &str) -> bool {
    matches!(
        stem,
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

/// Manages verified per-version app directories, SHA-256 inventories, atomic state swaps,
/// rollback, and crash-safe journaled uninstall under one root directory.
pub struct VerifiedRoot {
    path: PathBuf,
}

impl VerifiedRoot {
    pub fn open(path: &Path) -> Result<Self, String> {
        let mut ancestor = PathBuf::new();
        for component in path.components() {
            ancestor.push(component.as_os_str());
            match fs::symlink_metadata(&ancestor) {
                Ok(meta) if is_link(&meta) => return Err("install root contains a link or reparse point".into()),
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(format!("inspect install root: {error}")),
            }
        }
        fs::create_dir_all(path).map_err(|e| format!("create install root: {e}"))?;
        guard_dir(path)?;
        let path = path.canonicalize().map_err(|e| format!("canonicalize install root: {e}"))?;
        let root = Self { path };
        root.recover()?;
        Ok(root)
    }

    fn state_path(&self) -> PathBuf {
        self.path.join("verified-installed.json")
    }

    fn backup_path(&self) -> PathBuf {
        self.path.join("verified-installed.backup.json")
    }

    fn uninstall_journal_path(&self) -> PathBuf {
        self.path.join("uninstall-journal.json")
    }

    fn app_path(&self, id: &str) -> Result<PathBuf, String> {
        if CraftApp::by_id(id).is_none() {
            return Err("unknown app ID".into());
        }
        let path = self.path.join("apps").join(id);
        guard_existing_ancestors(&self.path, &path)?;
        Ok(path)
    }

    fn version_path(&self, receipt: &Receipt) -> Result<PathBuf, String> {
        validate_version(&receipt.version)?;
        let path = self.app_path(&receipt.app_id)?.join(&receipt.version);
        guard_existing_ancestors(&self.path, &path)?;
        Ok(path)
    }

    pub fn state(&self) -> Result<InstalledState, String> {
        InstalledState::load(&self.state_path())
    }

    /// Recovers an interrupted receipt commit or uninstall journal.
    pub fn recover(&self) -> Result<(), String> {
        let state = self.state_path();
        let backup = self.backup_path();
        if !state.exists() && backup.exists() {
            guard_file(&backup)?;
            InstalledState::load(&backup)?;
            fs::rename(&backup, &state).map_err(|e| format!("restore verified state: {e}"))?;
        }
        self.state()?;
        self.recover_uninstall()
    }

    /// Scans `dir` and computes a complete SHA-256 file inventory.
    pub fn hash_directory(dir: &Path) -> Result<Vec<InstalledFile>, String> {
        guard_dir(dir)?;
        let mut files = Vec::new();
        collect_digests(dir, dir, &mut files)?;
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }

    /// Records an already-extracted version directory under `<root>/apps/<app_id>/<version>` and
    /// atomically updates the active receipt while retaining any prior version for rollback.
    pub fn record_installed(&self, receipt: Receipt) -> Result<(), String> {
        self.recover()?;
        self.verify_receipt(&receipt)?;
        let mut state = self.state()?;
        state.retained.retain(|old| !(old.app_id == receipt.app_id && old.version == receipt.version));
        if let Some(old) = state.receipt(&receipt.app_id).cloned() {
            state.retained.push(old);
        }
        state.installed.retain(|r| r.app_id != receipt.app_id);
        state.installed.push(receipt);
        self.commit(&state)
    }

    /// Verifies every inventoried file of `id` and returns its verified executable path.
    pub fn verified_entrypoint(&self, id: &str) -> Result<PathBuf, String> {
        self.recover()?;
        let state = self.state()?;
        let receipt = state.receipt(id).ok_or_else(|| "app is not installed".to_owned())?;
        self.verify_receipt(receipt)?;
        Ok(self.version_path(receipt)?.join(&receipt.entrypoint))
    }

    /// Returns whether a distinct, verified previous version is available for rollback.
    pub fn can_rollback(&self, id: &str) -> bool {
        self.state().ok().is_some_and(|state| {
            state.receipt(id).is_some_and(|current| {
                state
                    .retained
                    .iter()
                    .rev()
                    .find(|r| r.app_id == id && r.version != current.version)
                    .is_some_and(|previous| self.verify_receipt(previous).is_ok())
            })
        })
    }

    /// Restores the most recent verified retained version of `id`.
    pub fn rollback(&self, id: &str) -> Result<(), String> {
        self.recover()?;
        let mut state = self.state()?;
        let current = state.receipt(id).cloned().ok_or_else(|| "app is not installed".to_owned())?;
        let idx = state
            .retained
            .iter()
            .rposition(|r| r.app_id == id && r.version != current.version)
            .ok_or_else(|| "no distinct previous version".to_owned())?;
        self.verify_receipt(&state.retained[idx])?;
        let previous = state.retained.remove(idx);
        state.retained.push(current);
        state.installed.retain(|r| r.app_id != id);
        state.installed.push(previous);
        self.commit(&state)
    }

    /// Journaled uninstall: verifies all owned versions, parks them under `.uninstall-*`, commits
    /// state without the app, then deletes only inventoried directories.
    pub fn uninstall(&self, id: &str) -> Result<(), String> {
        self.recover()?;
        let mut state = self.state()?;
        let owned = self.collect_owned_versions(&state, id)?;
        let app_dir = self.app_path(id)?;
        let journal = self.reserve_parking_journal(id, &app_dir, &owned)?;
        self.write_uninstall_journal(&journal)?;
        let commit_res = (|| {
            for item in &journal.versions {
                let target = self.version_path(&item.receipt)?;
                let parked = app_dir.join(&item.parked_name);
                fs::rename(&target, &parked).map_err(|e| format!("park installed files: {e}"))?;
            }
            state.installed.retain(|r| r.app_id != id);
            state.retained.retain(|r| r.app_id != id);
            self.commit(&state)
        })();
        if let Err(error) = commit_res {
            return match self.recover_uninstall() {
                Ok(()) => Err(error),
                Err(recovery) => Err(format!("{error}; uninstall recovery pending: {recovery}")),
            };
        }
        self.recover_uninstall()
    }

    fn collect_owned_versions(&self, state: &InstalledState, id: &str) -> Result<Vec<Receipt>, String> {
        let receipt = state.receipt(id).ok_or_else(|| "app is not installed".to_owned())?.clone();
        self.verify_receipt(&receipt)?;
        let mut owned = vec![receipt];
        for retained in state.retained.iter().filter(|r| r.app_id == id) {
            if !owned.iter().any(|r| r.version == retained.version) {
                self.verify_receipt(retained)?;
                owned.push(retained.clone());
            }
        }
        Ok(owned)
    }

    fn reserve_parking_journal(&self, id: &str, app_dir: &Path, owned: &[Receipt]) -> Result<UninstallJournal, String> {
        let mut versions = Vec::with_capacity(owned.len());
        for receipt in owned {
            let parked = Builder::new().prefix(".uninstall-").tempdir_in(app_dir).map_err(|e| e.to_string())?;
            let parked_path = parked.keep();
            fs::remove_dir(&parked_path).map_err(|e| e.to_string())?;
            let parked_name = parked_path.file_name().ok_or_else(|| "invalid uninstall parking path".to_owned())?.to_string_lossy().into_owned();
            versions.push(ParkedVersion { receipt: receipt.clone(), parked_name });
        }
        Ok(UninstallJournal { schema: 1, app_id: id.to_string(), versions })
    }

    fn commit(&self, new_state: &InstalledState) -> Result<(), String> {
        new_state.validate()?;
        let mut temp = NamedTempFile::new_in(&self.path).map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut temp, new_state).map_err(|e| e.to_string())?;
        temp.as_file_mut().sync_all().map_err(|e| e.to_string())?;
        let state = self.state_path();
        let backup = self.backup_path();
        if backup.exists() {
            guard_file(&backup)?;
        }
        if state.exists() {
            guard_file(&state)?;
            let mut source = File::open(&state).map_err(|e| e.to_string())?;
            let mut backup_temp = NamedTempFile::new_in(&self.path).map_err(|e| e.to_string())?;
            io::copy(&mut source, &mut backup_temp).map_err(|e| e.to_string())?;
            backup_temp.as_file_mut().sync_all().map_err(|e| e.to_string())?;
            fs::rename(backup_temp.into_temp_path(), &backup).map_err(|e| format!("save rollback receipt: {e}"))?;
        }
        fs::rename(temp.into_temp_path(), &state).map_err(|e| format!("commit verified state: {e}"))
    }

    fn write_uninstall_journal(&self, journal: &UninstallJournal) -> Result<(), String> {
        self.validate_uninstall_journal(journal)?;
        let path = self.uninstall_journal_path();
        if path_occupied(&path)? {
            return Err("unfinished uninstall requires recovery".into());
        }
        let bytes = serde_json::to_vec(journal).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_UNINSTALL_JOURNAL_BYTES {
            return Err("uninstall journal exceeds 2 MiB".into());
        }
        let mut temp = NamedTempFile::new_in(&self.path).map_err(|e| e.to_string())?;
        temp.write_all(&bytes).map_err(|e| e.to_string())?;
        temp.as_file_mut().sync_all().map_err(|e| e.to_string())?;
        fs::rename(temp.into_temp_path(), &path).map_err(|e| format!("commit uninstall journal: {e}"))
    }

    fn validate_uninstall_journal(&self, journal: &UninstallJournal) -> Result<(), String> {
        if journal.schema != 1 || CraftApp::by_id(&journal.app_id).is_none() || journal.versions.is_empty() {
            return Err("invalid uninstall journal".into());
        }
        let mut versions = HashSet::new();
        let mut names = HashSet::new();
        for item in &journal.versions {
            if item.receipt.app_id != journal.app_id
                || !versions.insert(item.receipt.version.as_str())
                || !item.parked_name.starts_with(".uninstall-")
                || !names.insert(item.parked_name.as_str())
                || item.parked_name.contains('/')
            {
                return Err("invalid uninstall journal entry".into());
            }
            validate_relative_path(&item.parked_name)?;
            self.version_path(&item.receipt)?;
        }
        Ok(())
    }

    fn read_uninstall_journal(&self) -> Result<Option<UninstallJournal>, String> {
        let path = self.uninstall_journal_path();
        if !path_occupied(&path)? {
            return Ok(None);
        }
        guard_file(&path)?;
        if fs::metadata(&path).map_err(|e| e.to_string())?.len() > MAX_UNINSTALL_JOURNAL_BYTES {
            return Err("uninstall journal exceeds 2 MiB".into());
        }
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        let journal: UninstallJournal = serde_json::from_slice(&bytes).map_err(|e| format!("invalid uninstall journal: {e}"))?;
        self.validate_uninstall_journal(&journal)?;
        Ok(Some(journal))
    }

    fn recover_uninstall(&self) -> Result<(), String> {
        let Some(journal) = self.read_uninstall_journal()? else {
            return Ok(());
        };
        let still_installed = self.state()?.receipt(&journal.app_id).is_some();
        let app_dir = self.app_path(&journal.app_id)?;
        for item in journal.versions.iter().rev() {
            self.recover_parked_version(&app_dir, item, still_installed)?;
        }
        fs::remove_file(self.uninstall_journal_path()).map_err(|e| format!("finish uninstall recovery: {e}"))
    }

    fn recover_parked_version(&self, app_dir: &Path, item: &ParkedVersion, still_installed: bool) -> Result<(), String> {
        let target = self.version_path(&item.receipt)?;
        let parked = app_dir.join(&item.parked_name);
        let target_exists = path_occupied(&target)?;
        let parked_exists = path_occupied(&parked)?;
        if still_installed {
            match (target_exists, parked_exists) {
                (false, true) => {
                    guard_dir(&parked)?;
                    fs::rename(&parked, &target).map_err(|e| format!("restore parked app version: {e}"))?;
                }
                (true, false) => {}
                _ => return Err("uninstall recovery found conflicting version paths".into()),
            }
            return self.verify_receipt(&item.receipt);
        }
        if parked_exists {
            if target_exists {
                return Err("uninstall cleanup found conflicting version paths".into());
            }
            verify_remaining_inventory(&parked, &item.receipt)?;
            return fs::remove_dir_all(&parked).map_err(|e| format!("complete interrupted uninstall: {e}"));
        }
        if target_exists {
            return Err("uninstall cleanup found an unowned version directory".into());
        }
        Ok(())
    }

    pub fn verify_receipt(&self, receipt: &Receipt) -> Result<(), String> {
        let root = self.version_path(receipt)?;
        verify_inventory(&root, receipt)
    }
}

/// Verifies every file and directory inside `root` matches `receipt`'s exact SHA-256 inventory.
pub fn verify_inventory(root: &Path, receipt: &Receipt) -> Result<(), String> {
    if receipt.files.is_empty() {
        return Err("receipt has no verified file inventory".into());
    }
    guard_dir(root)?;
    let expected: HashSet<String> = receipt.files.iter().map(|f| f.path.to_ascii_lowercase()).collect();
    let expected_dirs = parent_directories(&receipt.files);
    let mut actual = HashSet::new();
    let mut actual_dirs = HashSet::new();
    scan_files(root, root, &mut actual, &mut actual_dirs)?;
    if expected != actual || expected_dirs != actual_dirs {
        return Err("installed file inventory changed".into());
    }
    for item in &receipt.files {
        let file = root.join(&item.path);
        guard_file(&file)?;
        let (bytes, sha) = file_digest(&file)?;
        if bytes != item.bytes || sha != item.sha256 {
            return Err("installed file hash changed".into());
        }
    }
    if !expected.contains(&receipt.entrypoint.to_ascii_lowercase()) {
        return Err("entrypoint missing from inventory".into());
    }
    Ok(())
}

fn verify_remaining_inventory(root: &Path, receipt: &Receipt) -> Result<(), String> {
    guard_dir(root)?;
    let mut actual = HashSet::new();
    let mut actual_dirs = HashSet::new();
    scan_files(root, root, &mut actual, &mut actual_dirs)?;
    let expected: HashSet<String> = receipt.files.iter().map(|file| file.path.to_ascii_lowercase()).collect();
    if !actual.is_subset(&expected) || !actual_dirs.is_subset(&parent_directories(&receipt.files)) {
        return Err("uninstall parking contains an unowned file".into());
    }
    for file in &receipt.files {
        if actual.contains(&file.path.to_ascii_lowercase()) {
            let path = root.join(&file.path);
            guard_file(&path)?;
            let (bytes, sha) = file_digest(&path)?;
            if bytes != file.bytes || sha != file.sha256 {
                return Err("uninstall parking contains a changed file".into());
            }
        }
    }
    Ok(())
}

fn collect_digests(root: &Path, dir: &Path, out: &mut Vec<InstalledFile>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if is_link(&meta) {
            return Err("directory contains a symlink or reparse point".into());
        }
        if meta.is_dir() {
            collect_digests(root, &path, out)?;
        } else if meta.is_file() {
            let rel = path.strip_prefix(root).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
            validate_relative_path(&rel)?;
            let (bytes, sha256) = file_digest(&path)?;
            out.push(InstalledFile { path: rel, bytes, sha256 });
        } else {
            return Err("directory contains a special file".into());
        }
    }
    Ok(())
}

fn file_digest(path: &Path) -> Result<(u64, String), String> {
    let mut file = OpenOptions::new().read(true).open(path).map_err(|e| e.to_string())?;
    let mut digest = Sha256::new();
    let mut count = 0u64;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        count = count.checked_add(n as u64).ok_or_else(|| "file size overflow".to_owned())?;
        digest.update(&buf[..n]);
    }
    let mut hex = String::with_capacity(64);
    for b in digest.finalize() {
        let _ = write!(hex, "{b:02x}");
    }
    Ok((count, hex))
}

fn parent_directories(files: &[InstalledFile]) -> HashSet<String> {
    let mut dirs = HashSet::new();
    for file in files {
        let mut parent = file.path.as_str();
        while let Some((prefix, _)) = parent.rsplit_once('/') {
            dirs.insert(prefix.to_ascii_lowercase());
            parent = prefix;
        }
    }
    dirs
}

fn scan_files(root: &Path, path: &Path, found: &mut HashSet<String>, dirs: &mut HashSet<String>) -> Result<(), String> {
    for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let item = entry.path();
        let meta = fs::symlink_metadata(&item).map_err(|e| e.to_string())?;
        if is_link(&meta) {
            return Err("installed tree contains a symlink or reparse point".into());
        }
        let rel = item.strip_prefix(root).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/").to_ascii_lowercase();
        if meta.is_dir() {
            dirs.insert(rel);
            scan_files(root, &item, found, dirs)?;
        } else if meta.is_file() {
            found.insert(rel);
        } else {
            return Err("installed tree contains a special file".into());
        }
    }
    Ok(())
}

fn path_occupied(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.to_string()),
    }
}

fn guard_dir(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if is_link(&meta) || !meta.is_dir() {
        return Err("expected a real directory".into());
    }
    Ok(())
}

fn guard_file(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if is_link(&meta) || !meta.is_file() {
        return Err("expected a regular file".into());
    }
    Ok(())
}

fn guard_existing_ancestors(root: &Path, target: &Path) -> Result<(), String> {
    let rel = target.strip_prefix(root).map_err(|_| "path escapes install root".to_owned())?;
    let mut current = root.to_path_buf();
    for component in rel.components() {
        current.push(component.as_os_str());
        match fs::symlink_metadata(&current) {
            Ok(meta) if is_link(&meta) => return Err("path traverses a link or reparse point".into()),
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => break,
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(())
}

fn is_link(meta: &fs::Metadata) -> bool {
    crate::paths::linked(meta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_validation_rejects_traversal_and_reserved_names() {
        for bad in ["../bad.exe", "/bad.exe", "C:/bad.exe", "dir\\bad.exe", "CON.exe", "a//b.exe", "a/./b.exe"] {
            assert!(validate_relative_path(bad).is_err(), "{bad}");
        }
        assert!(validate_relative_path("bin/filmstrike.exe").is_ok());
    }

    #[test]
    fn inventory_update_rollback_and_journaled_uninstall() {
        let tmp = tempfile::tempdir().unwrap();
        let root = VerifiedRoot::open(tmp.path()).unwrap();

        let v1_dir = tmp.path().join("apps/filmstrike/1.0.0");
        fs::create_dir_all(&v1_dir).unwrap();
        fs::write(v1_dir.join("filmstrike.exe"), b"v1-binary").unwrap();
        let r1 = Receipt {
            app_id: "filmstrike".into(),
            version: "1.0.0".into(),
            platform: "windows".into(),
            arch: "x86_64".into(),
            entrypoint: "filmstrike.exe".into(),
            files: VerifiedRoot::hash_directory(&v1_dir).unwrap(),
        };
        root.record_installed(r1).unwrap();
        assert!(!root.can_rollback("filmstrike"));
        assert!(root.verified_entrypoint("filmstrike").is_ok());

        let v2_dir = tmp.path().join("apps/filmstrike/1.1.0");
        fs::create_dir_all(&v2_dir).unwrap();
        fs::write(v2_dir.join("filmstrike.exe"), b"v2-binary").unwrap();
        let r2 = Receipt {
            app_id: "filmstrike".into(),
            version: "1.1.0".into(),
            platform: "windows".into(),
            arch: "x86_64".into(),
            entrypoint: "filmstrike.exe".into(),
            files: VerifiedRoot::hash_directory(&v2_dir).unwrap(),
        };
        root.record_installed(r2).unwrap();
        assert!(root.can_rollback("filmstrike"));
        root.rollback("filmstrike").unwrap();
        assert_eq!(root.state().unwrap().receipt("filmstrike").unwrap().version, "1.0.0");

        // Tampering fails verification.
        fs::write(v1_dir.join("filmstrike.exe"), b"tampered").unwrap();
        assert!(root.verified_entrypoint("filmstrike").is_err());
        fs::write(v1_dir.join("filmstrike.exe"), b"v1-binary").unwrap();
        assert!(root.verified_entrypoint("filmstrike").is_ok());

        root.uninstall("filmstrike").unwrap();
        assert!(root.state().unwrap().receipt("filmstrike").is_none());
        assert!(!v1_dir.exists() && !v2_dir.exists());
    }
}
