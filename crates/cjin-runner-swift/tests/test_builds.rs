// codechi:test zit
use cjin_runner::FILLING;
use cjin_runner_swift::{Built, Record, TestBuilds};
use std::sync::atomic::{AtomicU64, Ordering};
use std::{fs, path::{Path, PathBuf}, process::Command, time::{Duration, SystemTime, UNIX_EPOCH}};

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("jin-swift-builds-{}-{}-{}",
            std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

fn git(top: &Path, args: &[&str]) -> String {
    let output = Command::new("git").current_dir(top).args(args).env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid").env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid").output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_string()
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

#[test]
fn hold_slots_and_folder_keys() {
    let dir = Sandbox::new();
    let top_a = dir.0.join("a");
    let top_b = dir.0.join("b");
    fs::create_dir(&top_a).unwrap();
    fs::create_dir(&top_b).unwrap();
    let first = TestBuilds::new(&dir.0, &top_a, None);
    let second = TestBuilds::new(&dir.0, &top_a, None);
    let zero = first.hold("pkg").unwrap();
    let one = second.hold("pkg").unwrap();
    for (slot, number) in [(&zero, "0"), (&one, "1"), (&first.hold("pkg").unwrap(), "0")] {
        assert!(slot.ends_with(Path::new("pkg").join(number)), "{}", slot.display());
        assert_eq!(fs::read_dir(slot).unwrap().count(), 1);
    }
    drop(first);
    let again = TestBuilds::new(&dir.0, &top_a, None);
    assert_eq!(again.hold("pkg").unwrap(), zero);
    let other = TestBuilds::new(&dir.0, &top_b, None);
    let other_slot = other.hold("pkg").unwrap();
    assert_ne!(zero.parent().unwrap().parent(), other_slot.parent().unwrap().parent());
}

#[test]
fn hold_sweeps_only_gone_unlocked_known_folders() {
    let dir = Sandbox::new();
    let live_top = dir.0.join("live");
    let held_top = dir.0.join("held");
    fs::create_dir(&live_top).unwrap();
    fs::create_dir(&held_top).unwrap();
    let live = TestBuilds::new(&dir.0, &live_top, None);
    let live_key = live.hold("pkg").unwrap().parent().unwrap().parent().unwrap().to_path_buf();
    let held = TestBuilds::new(&dir.0, &held_top, None);
    let held_key = held.hold("pkg").unwrap().parent().unwrap().parent().unwrap().to_path_buf();
    fs::remove_dir(&held_top).unwrap();
    let work = dir.0.join("swift/work");
    for key in ["gone", "unknown"] { fs::create_dir_all(work.join(key).join("pkg/0")).unwrap(); }
    fs::write(work.join("gone/.cjin-folder"), dir.0.join("missing").to_str().unwrap()).unwrap();
    let trigger_top = dir.0.join("trigger");
    fs::create_dir(&trigger_top).unwrap();
    let trigger = TestBuilds::new(&dir.0, &trigger_top, None);
    trigger.hold("pkg").unwrap();
    for (path, kept) in [(work.join("gone"), false), (work.join("unknown"), true), (held_key, true), (live_key, true)] {
        assert_eq!(path.exists(), kept, "{}", path.display());
    }
}

#[test]
fn ancestor_fill_and_prune_changed_target() {
    let dir = Sandbox::new();
    let top_a = dir.0.join("a");
    fs::create_dir(&top_a).unwrap();
    git(&top_a, &["init", "-q"]);
    git(&top_a, &["commit", "-q", "--allow-empty", "-m", "C"]);
    let c = git(&top_a, &["rev-parse", "HEAD"]);
    git(&top_a, &["commit", "-q", "--allow-empty", "-m", "D"]);
    let d = git(&top_a, &["rev-parse", "HEAD"]);
    let top_b = dir.0.join("b");
    git(&dir.0, &["clone", "-q", top_a.to_str().unwrap(), top_b.to_str().unwrap()]);
    let first = TestBuilds::new(&dir.0, &top_a, Some(c.clone()));
    let slot = first.hold("pkg").unwrap();
    for path in ["arm64-apple-macosx/debug/Lib.build/x.o", "arm64-apple-macosx/debug/Modules/Lib.swiftmodule", "out/Intermediates.noindex/Pkg.build/Debug/LibTests-p.build/y.o", "out/Products/Debug/LibTests.xctest"] { file(&slot, path); }
    let original = record();
    first.place("pkg", &original);
    let second = TestBuilds::new(&dir.0, &top_b, Some(d));
    let filled = second.hold("pkg").unwrap();
    assert_ne!(slot, filled);
    assert!(second.started("pkg").unwrap().contains(&format!("started from the cache of commit {c}")));
    for path in ["arm64-apple-macosx/debug/Lib.build/x.o", "arm64-apple-macosx/debug/Modules/Lib.swiftmodule", "out/Intermediates.noindex/Pkg.build/Debug/LibTests-p.build/y.o", "out/Products/Debug/LibTests.xctest"] { assert!(filled.join(path).exists(), "{path}"); }
    let mut changed = original.clone();
    changed.targets.get_mut("Lib").unwrap().files.insert("file:source".into(), "new".into());
    assert_eq!(second.prune("pkg", &changed).unwrap(), ["Lib"]);
    for (path, kept) in [("arm64-apple-macosx/debug/Lib.build", false), ("arm64-apple-macosx/debug/Modules/Lib.swiftmodule", false), ("out/Intermediates.noindex/Pkg.build/Debug/LibTests-p.build", true), ("out/Products/Debug/LibTests.xctest", true), (".cjin-lock", true)] { assert_eq!(filled.join(path).exists(), kept, "{path}"); }
    assert_eq!(second.prune("pkg", &changed).unwrap(), Vec::<String>::new());
}

#[test]
fn ancestor_fill_passes_over_and_keeps_gone_commit() {
    let dir = Sandbox::new();
    let top_a = dir.0.join("a");
    fs::create_dir(&top_a).unwrap();
    git(&top_a, &["init", "-q"]);
    git(&top_a, &["commit", "-q", "--allow-empty", "-m", "ancestor"]);
    let ancestor = git(&top_a, &["rev-parse", "HEAD"]);
    git(&top_a, &["commit", "-q", "--allow-empty", "-m", "child"]);
    let child = git(&top_a, &["rev-parse", "HEAD"]);
    let top_b = dir.0.join("b");
    git(&dir.0, &["clone", "-q", top_a.to_str().unwrap(), top_b.to_str().unwrap()]);
    let first = TestBuilds::new(&dir.0, &top_a, Some(ancestor.clone()));
    let slot = first.hold("pkg").unwrap();
    file(&slot, "product");
    first.place("pkg", &record());
    let gone = dir.0.join("swift/cache/pkg/0000000000000000000000000000000000000000");
    fs::create_dir(&gone).unwrap();
    fs::write(gone.join(".cjin-origin"), "gone").unwrap();
    let second = TestBuilds::new(&dir.0, &top_b, Some(child));
    let filled = second.hold("pkg").unwrap();
    assert!(second.started("pkg").unwrap().contains(&format!("started from the cache of commit {ancestor}")));
    assert!(filled.join("product").exists());
    assert!(gone.is_dir());
}

#[test]
fn prune_manifest_and_hyphenated_module_artifacts() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let mut original = record();
    original.targets.insert("A-B".into(), Built { module: "A_B".into(), ..Built::default() });
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    for path in ["arch/debug/A-B.build/x", "arch/debug/Modules/A_B.swiftmodule", "out/Intermediates.noindex/P.build/Debug/A-B-p.build/x", "out/Intermediates.noindex/P.build/Debug/A-B.build/x", "out/Intermediates.noindex/P.build/Debug/Other.build/x", "out/Products/Debug/A_B.swiftmodule/x", "out/Products/Debug/Other.swiftmodule/x", "Other.o", "arch/debug/Lib.build/x", "arch/debug/LibTests.build/x"] { file(&slot, path); }
    first.place("pkg", &original);
    let second = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let filled = second.hold("pkg").unwrap();
    let mut changed = original;
    changed.manifest = "changed".into();
    assert_eq!(second.prune("pkg", &changed).unwrap(), ["A-B", "Lib", "LibTests"]);
    for (path, kept) in [("arch/debug/A-B.build", false), ("arch/debug/Modules/A_B.swiftmodule", false), ("out/Intermediates.noindex/P.build/Debug/A-B-p.build", false), ("out/Intermediates.noindex/P.build/Debug/A-B.build", false), ("out/Intermediates.noindex/P.build/Debug/Other.build", true), ("out/Products/Debug/A_B.swiftmodule", false), ("out/Products/Debug/Other.swiftmodule", true), ("Other.o", true), ("arch/debug/Lib.build", false), ("arch/debug/LibTests.build", false), (".cjin-lock", true)] { assert_eq!(filled.join(path).exists(), kept, "{path}"); }
    assert!(second.prune("pkg", &changed).unwrap().is_empty());
}

#[test]
fn place_records_once_and_evicts_only_oldest_valid_caches() {
    let dir = Sandbox::new();
    git(&dir.0, &["init", "-q"]);
    let commit = || {
        git(&dir.0, &["commit", "-q", "--allow-empty", "-m", "C"]);
        git(&dir.0, &["rev-parse", "HEAD"])
    };
    let cache = dir.0.join("swift/cache/pkg");
    let first_commit = commit();
    let first = TestBuilds::new(&dir.0, &dir.0, Some(first_commit.clone()));
    let slot = first.hold("pkg").unwrap();
    file(&slot, "product");
    let original = record();
    file(&cache, ".tmp-dead/.cjin-lock");
    file(&cache, ".tmp-live/.cjin-lock");
    let live = cache.join(".tmp-live/.cjin-lock");
    let _held = cjin_runner::HeldLock::try_hold(fs::File::open(&live).unwrap()).unwrap();
    first.place("pkg", &original);
    assert!(!cache.join(".tmp-dead").exists());
    assert!(live.is_file());
    assert!(cache.join(&first_commit).join(".cjin-lock").is_file());
    let marker = cache.join(&first_commit).join(".cjin-origin");
    let text = fs::read_to_string(&marker).unwrap();
    let mut expected = original.clone();
    expected.commit = first_commit.clone();
    assert_eq!(Record::from_json(&text), Some(expected));
    file(&slot, "later");
    let mut changed = original.clone();
    changed.manifest = "changed".into();
    first.place("pkg", &changed);
    assert_eq!(fs::read_to_string(&marker).unwrap(), text);
    assert!(!cache.join(&first_commit).join("later").exists());
    fs::File::open(&marker).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(1)).unwrap();
    let second_commit = commit();
    let second = TestBuilds::new(&dir.0, &dir.0, Some(second_commit.clone()));
    second.hold("pkg").unwrap();
    second.place("pkg", &original);
    fs::File::open(cache.join(&second_commit).join(".cjin-origin")).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(2)).unwrap();
    for (name, marker) in [("F".repeat(40), true), ("c".repeat(40), false), (".tmp".into(), true)] {
        fs::create_dir(cache.join(&name)).unwrap();
        if marker { fs::write(cache.join(name).join(".cjin-origin"), "not a record").unwrap(); }
    }
    let third_commit = commit();
    let third = TestBuilds::new(&dir.0, &dir.0, Some(third_commit.clone()));
    third.hold("pkg").unwrap();
    third.place("pkg", &original);
    fs::File::open(cache.join(&third_commit).join(".cjin-origin")).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(3)).unwrap();
    let fourth_commit = commit();
    let fourth = TestBuilds::new(&dir.0, &dir.0, Some(fourth_commit.clone()));
    fourth.hold("pkg").unwrap();
    fourth.place("pkg", &original);
    for (name, kept) in [(first_commit, false), (second_commit, true), (third_commit, true), (fourth_commit, true), ("F".repeat(40), true), ("c".repeat(40), true), (".tmp".into(), true)] { assert_eq!(cache.join(&name).exists(), kept, "{name}"); }
}

#[test]
fn hold_refills_an_interrupted_slot() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    file(&slot, "product");
    first.place("pkg", &record());
    drop(first);
    fs::remove_file(slot.join("product")).unwrap();
    fs::write(slot.join(FILLING), []).unwrap();
    file(&slot, "stray");

    let next = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    assert_eq!(next.hold("pkg").unwrap(), slot);
    assert!(slot.ends_with("pkg/0"));
    assert!(!slot.join("stray").exists());
    assert!(!slot.join(FILLING).exists());
    assert!(slot.join("product").is_file());
    assert!(next.started("pkg").unwrap().contains(&format!("started from the cache of commit {commit}")));
}

#[cfg(unix)]
#[test]
fn hold_refills_after_filler_is_killed() {
    use std::{env, os::unix::process::ExitStatusExt, thread, time::Instant};

    let commit = "a".repeat(40);
    if let Some(root) = env::var_os("JIN_FILL_CHILD") {
        let sandbox = Path::new(&root);
        TestBuilds::new(sandbox, sandbox, Some(commit)).hold("pkg").unwrap();
        return;
    }

    let dir = Sandbox::new();
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    file(&slot, "product");
    first.place("pkg", &record());
    drop(first);
    fs::remove_file(slot.join("product")).unwrap();
    let blocker = dir.0.join("swift/cache/pkg").join(&commit).join("blocker");
    assert!(Command::new("mkfifo").arg(&blocker).status().unwrap().success());
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--exact", thread::current().name().unwrap()])
        .env("JIN_FILL_CHILD", &dir.0)
        .spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    let filling = slot.join(FILLING);
    let partial = slot.join("blocker");
    while !filling.exists() || !partial.is_file() {
        if let Some(status) = child.try_wait().unwrap() {
            panic!("filler exited before blocking on the FIFO: {status}");
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("filler did not reach the FIFO in slot 0 within 30 seconds");
        }
        thread::yield_now();
    }
    child.kill().unwrap();
    assert_eq!(child.wait().unwrap().signal(), Some(9));
    assert!(filling.exists());
    fs::remove_file(blocker).unwrap();

    let next = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    assert_eq!(next.hold("pkg").unwrap(), slot);
    assert!(slot.ends_with("pkg/0"));
    assert!(!filling.exists());
    assert!(!partial.exists());
    assert_eq!(fs::read(slot.join("product")).unwrap(), b"built");
    assert!(next.started("pkg").unwrap().contains(&format!("started from the cache of commit {commit}")));
}

#[test]
fn hold_without_base_does_not_fill_or_place() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    file(&slot, "product");
    first.place("pkg", &record());
    let second = TestBuilds::new(&dir.0, &dir.0, None);
    let empty = second.hold("pkg").unwrap();
    assert_eq!(fs::read_dir(&empty).unwrap().count(), 1);
    assert!(!empty.join("product").exists());
    assert!(second.started("pkg").unwrap().contains("had no cache to start from: no base was given"));
    let other = second.hold("other").unwrap();
    file(&other, "product");
    second.place("other", &record());
    assert!(!dir.0.join("swift/cache/other").exists());
}

#[test]
fn a_git_fault_in_the_cache_choice_is_the_git_tool_fault() {
    let dir = Sandbox::new();
    let first = TestBuilds::new(&dir.0, &dir.0, Some("a".repeat(40)));
    let slot = first.hold("pkg").unwrap();
    file(&slot, "product");
    first.place("pkg", &record());
    let second = TestBuilds::new(&dir.0, &dir.0, Some("b".repeat(40)));
    let fault = second.hold("pkg").unwrap_err();
    assert!(fault.starts_with("4:git cat-file -e"), "{fault}");
    assert!(fault.contains("tool fault: git; slower path: the same command once git answers"), "{fault}");
}
