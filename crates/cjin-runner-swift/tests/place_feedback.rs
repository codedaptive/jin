// codechi:test zit
use cjin_runner_swift::{Built, Record, TestBuilds};
use std::sync::{Mutex, atomic::{AtomicU64, Ordering}};
use std::{fs, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};
#[cfg(target_os = "macos")]
use std::process::Command;

static REMOVALS_TEST: Mutex<()> = Mutex::new(());

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("jin-swift-feedback-{}-{}-{}",
            std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        #[cfg(target_os = "macos")]
        let _ = Command::new("/usr/bin/chflags").args(["-R", "nouchg"]).arg(&self.0).status();
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn file(root: &Path, path: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "built").unwrap();
}

fn record() -> Record {
    let mut record = Record { manifest: "manifest".into(), resolved: "resolved".into(), ..Record::default() };
    for name in ["Lib", "LibTests"] {
        record.targets.insert(name.into(), Built { module: name.into(), files: [("file:source".into(), "old".into())].into() });
    }
    record
}

#[cfg(target_os = "macos")]
#[test]
fn place_names_a_removal_it_cannot_make_as_feedback() {
    let _guard = REMOVALS_TEST.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Sandbox::new();
    let commit = "c".repeat(40);
    let builds = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = builds.hold("pkg").unwrap();
    file(&slot, "out/ModuleCache.noindex/Session.modulevalidation");
    file(&slot, "out/Products/Debug/LibTests.xctest");
    let protected = slot.join("out/ModuleCache.noindex/Session.modulevalidation");
    assert!(Command::new("/usr/bin/chflags").arg("uchg").arg(&protected).status().unwrap().success());
    builds.place("pkg", &record());
    let lines = cjin_runner::take_removal_lines();
    let cache_dir = dir.0.join("swift/cache/pkg");
    let copies: Vec<_> = fs::read_dir(&cache_dir).into_iter().flatten().filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && path.file_name().unwrap().to_string_lossy().starts_with(".tmp-"))
        .collect();
    let unflagged = Command::new("/usr/bin/chflags").args(["-R", "nouchg"]).arg(&dir.0).status();
    assert!(unflagged.unwrap().success());
    assert!(!cache_dir.join(&commit).exists());
    let matching: Vec<_> = lines.iter().filter(|line| line.contains(&commit)).collect();
    assert_eq!(matching.len(), 1, "{lines:?}");
    assert_eq!(copies.len(), 1, "{copies:?}");
    let temp = &copies[0];
    let line = matching[0];
    assert!(line.starts_with(&format!("could not remove {}: ", temp.join("out/ModuleCache.noindex").display())), "{line}");
    assert!(line.contains(&std::io::Error::from_raw_os_error(1).to_string()), "{line}");
    assert!(line.contains(&format!("no cache was placed for commit {commit}")), "{line}");
    assert!(line.contains(&format!("could not remove the copy it lets go either, {}", temp.display())), "{line}");
    assert_eq!(lines.iter().filter(|other| other.contains(&temp.display().to_string())).count(), 1, "{lines:?}");
}

#[cfg(target_os = "macos")]
#[test]
fn place_names_a_failed_removal_when_the_copy_is_discarded() {
    use std::os::unix::fs::PermissionsExt;

    let _guard = REMOVALS_TEST.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Sandbox::new();
    let commit = "f".repeat(40);
    let builds = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = builds.hold("pkg").unwrap();
    file(&slot, "out/ModuleCache.noindex/Session.modulevalidation");
    file(&slot, "out/Products/Debug/LibTests.xctest");
    fs::set_permissions(slot.join("out"), fs::Permissions::from_mode(0o555)).unwrap();
    builds.place("pkg", &record());
    let lines = cjin_runner::take_removal_lines();
    let cache_dir = dir.0.join("swift/cache/pkg");
    let copies: Vec<_> = fs::read_dir(&cache_dir).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().unwrap().to_string_lossy().starts_with(".tmp-"))
        .collect();
    fs::set_permissions(slot.join("out"), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!cache_dir.join(&commit).exists());
    assert!(copies.is_empty(), "{copies:?}");
    let matching: Vec<_> = lines.iter().filter(|line| line.contains(&commit)).collect();
    assert_eq!(matching.len(), 1, "{lines:?}");
    let line = matching[0];
    assert!(line.starts_with("could not remove "), "{line}");
    assert!(line.contains("/.tmp-"), "{line}");
    assert!(line.contains("/out/ModuleCache.noindex: "), "{line}");
    assert!(line.contains(&std::io::Error::from_raw_os_error(13).to_string()), "{line}");
    assert!(line.ends_with(&format!("; no cache was placed for commit {commit}")), "{line}");
    assert!(!line.contains("could not remove the copy it lets go either"), "{line}");
}

#[test]
fn place_adds_no_feedback_line_when_it_places() {
    let _guard = REMOVALS_TEST.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Sandbox::new();
    let commit = "d".repeat(40);
    let builds = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = builds.hold("pkg").unwrap();
    file(&slot, "out/Products/Debug/LibTests.xctest");
    builds.place("pkg", &record());
    let lines = cjin_runner::take_removal_lines();
    assert!(dir.0.join("swift/cache/pkg").join(&commit).join("out/Products/Debug/LibTests.xctest").is_file());
    assert!(!lines.iter().any(|line| line.contains(&commit)), "{lines:?}");
}
