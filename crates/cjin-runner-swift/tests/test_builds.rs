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

fn checkout(dir: &Sandbox, worktree: bool, ignored: bool) -> PathBuf {
    let repo = dir.0.join("repo");
    fs::create_dir(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    if ignored { fs::write(repo.join(".gitignore"), ".build/\n").unwrap(); }
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "initial"]);
    if !worktree { return repo; }
    let top = dir.0.join("checkout");
    git(&repo, &["worktree", "add", "-q", "--detach", top.to_str().unwrap()]);
    top
}

fn run_lock(run: &Path) -> PathBuf {
    let mut name = run.as_os_str().to_os_string();
    name.push(".lock");
    PathBuf::from(name)
}

fn placed_checkout(worktree: bool) {
    let dir = Sandbox::new();
    let top = checkout(&dir, worktree, worktree);
    let builds = TestBuilds::new(&dir.0.join("state"), &top, None);
    let slot = builds.hold("pkg", None).unwrap();
    let run = slot.parent().unwrap().parent().unwrap();
    if worktree {
        assert_eq!(run.parent().unwrap(), top.join(".build"));
        assert!(run.file_name().unwrap().to_str().unwrap().starts_with("ccjin-"));
    } else {
        assert_eq!(run.parent().unwrap(), top.join(".git/ccjin"));
    }
    assert!(slot.ends_with("pkg/0"));
    assert!(builds.unplaced().is_none());
    let lock = run_lock(run);
    assert!(lock.is_file());
    file(&slot, "product");
    assert_eq!(git(&top, &["status", "--porcelain"]), "");
    let run = run.to_path_buf();
    drop(builds);
    assert!(!run.exists());
    assert!(!lock.exists());
    assert_eq!(git(&top, &["status", "--porcelain"]), "");
}

#[test]
fn hold_in_git_directory() { placed_checkout(false); }

#[test]
fn hold_in_ignored_worktree_build() { placed_checkout(true); }

fn fallback_checkout(symlink: bool) {
    let dir = Sandbox::new();
    let top = checkout(&dir, true, symlink);
    let target = dir.0.join("target");
    if symlink {
        fs::create_dir(&target).unwrap();
        std::os::unix::fs::symlink(&target, top.join(".build")).unwrap();
        git(&top, &["add", "-f", ".build"]);
        git(&top, &["commit", "-q", "-m", "track build link"]);
    }
    let state = dir.0.join("state");
    let builds = TestBuilds::new(&state, &top, None);
    let slot = builds.hold("pkg", None).unwrap();
    assert!(slot.starts_with(state.join("swift/work")));
    assert!(builds.unplaced().is_some());
    file(&slot, "product");
    drop(builds);
    assert_eq!(git(&top, &["status", "--porcelain"]), "");
    if symlink { assert_eq!(fs::read_dir(target).unwrap().count(), 0); }
}

#[test]
fn hold_falls_back_when_worktree_build_is_not_ignored() { fallback_checkout(false); }

#[test]
fn hold_falls_back_when_worktree_build_is_a_symlink() { fallback_checkout(true); }

fn publish_from_checkout(end_call: bool) {
    let dir = Sandbox::new();
    let top = checkout(&dir, false, false);
    let commit = git(&top, &["rev-parse", "HEAD"]);
    let state = dir.0.join("state");
    let builds = TestBuilds::new(&state, &top, Some(commit.clone()));
    let slot = builds.hold("pkg", None).unwrap();
    let run = slot.parent().unwrap().parent().unwrap().to_path_buf();
    assert_eq!(run.parent().unwrap(), top.join(".git/ccjin"));
    let lock = run_lock(&run);
    file(&slot, "product");
    builds.place("pkg", &record());
    if end_call {
        builds.end_call();
        assert!(!run.exists());
        assert!(!lock.exists());
    }
    drop(builds);
    assert!(state.join("swift/cache/pkg").join(commit).join("product").is_file());
    assert!(!run.exists());
    assert!(!lock.exists());
}

#[test]
fn place_publishes_from_checkout_on_drop() { publish_from_checkout(false); }

#[test]
fn place_publishes_from_checkout_on_end_call() { publish_from_checkout(true); }

fn sweep_checkout(worktree: bool) {
    let dir = Sandbox::new();
    let top = checkout(&dir, worktree, worktree);
    let parent = if worktree { top.join(".build") } else { top.join(".git/ccjin") };
    fs::create_dir_all(&parent).unwrap();
    let prefix = if worktree { "ccjin-" } else { "" };
    let dead = parent.join(format!("{prefix}dead"));
    let nolock = parent.join(format!("{prefix}nolock"));
    let live = parent.join(format!("{prefix}live"));
    file(&dead, "partial");
    file(&nolock, "partial");
    file(&live, "partial");
    fs::write(run_lock(&dead), []).unwrap();
    let live_file = fs::File::options().create(true).write(true).read(true).open(run_lock(&live)).unwrap();
    let _held = cjin_runner::HeldLock::try_hold(live_file).unwrap();
    let builds = TestBuilds::new(&dir.0.join("state"), &top, None);
    builds.hold("pkg", None).unwrap();
    assert!(!dead.exists());
    assert!(!run_lock(&dead).exists());
    assert!(!nolock.exists());
    assert!(live.exists());
    assert!(run_lock(&live).exists());
}

#[test]
fn hold_sweeps_dead_git_runs() { sweep_checkout(false); }

#[test]
fn hold_sweeps_dead_worktree_runs() { sweep_checkout(true); }

#[test]
fn hold_slots_and_folder_keys() {
    let dir = Sandbox::new();
    let top_a = dir.0.join("a");
    let top_b = dir.0.join("b");
    fs::create_dir(&top_a).unwrap();
    fs::create_dir(&top_b).unwrap();
    let first = TestBuilds::new(&dir.0, &top_a, None);
    let second = TestBuilds::new(&dir.0, &top_a, None);
    let zero = first.hold("pkg", None).unwrap();
    let one = second.hold("pkg", None).unwrap();
    for (slot, number) in [(&zero, "0"), (&one, "1"), (&first.hold("pkg", None).unwrap(), "0")] {
        assert!(slot.ends_with(Path::new("pkg").join(number)), "{}", slot.display());
        assert_eq!(fs::read_dir(slot).unwrap().count(), 1);
    }
    drop(first);
    let again = TestBuilds::new(&dir.0, &top_a, None);
    assert_eq!(again.hold("pkg", None).unwrap(), zero);
    let other = TestBuilds::new(&dir.0, &top_b, None);
    let other_slot = other.hold("pkg", None).unwrap();
    assert_ne!(zero.parent().unwrap().parent(), other_slot.parent().unwrap().parent());
}

#[test]
fn hold_preserves_live_slots_and_removes_free_leftovers() {
    let dir = Sandbox::new();
    let live = TestBuilds::new(&dir.0, &dir.0, None);
    let slot = live.hold("pkg", None).unwrap();
    let leftover = slot.parent().unwrap().join("99");
    fs::create_dir(&leftover).unwrap();
    fs::write(leftover.join(".cjin-lock"), []).unwrap();
    let old_with_lock = slot.parent().unwrap().join(".old-with-lock");
    let old_without_lock = slot.parent().unwrap().join(".old-without-lock");
    fs::create_dir(&old_with_lock).unwrap();
    fs::write(old_with_lock.join(".cjin-lock"), []).unwrap();
    file(&old_with_lock, "partial");
    file(&old_without_lock, "partial");
    let next = TestBuilds::new(&dir.0, &dir.0, None);
    let next_slot = next.hold("pkg", None).unwrap();
    assert!(!old_with_lock.exists());
    assert!(!old_without_lock.exists());
    drop(next);
    assert!(slot.is_dir());
    assert!(!next_slot.exists());
    assert!(!leftover.exists());
    for path in [&old_with_lock, &old_without_lock] {
        assert!(!path.exists(), "{}", path.display());
    }
}

#[cfg(unix)]
#[test]
fn place_moves_the_slot_into_the_cache_on_drop() {
    use std::os::unix::fs::MetadataExt;
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let builds = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = builds.hold("pkg", None).unwrap();
    file(&slot, "product");
    let inode = fs::metadata(slot.join("product")).unwrap().ino();
    builds.place("pkg", &record());
    drop(builds);
    let cache = dir.0.join("swift/cache/pkg").join(commit);
    assert!(cache.is_dir());
    assert_eq!(fs::metadata(cache.join("product")).unwrap().ino(), inode);
    assert!(!slot.exists());
}

#[cfg(unix)]
#[test]
fn end_call_moves_the_slot_once_and_leaves_the_cache_unchanged() {
    use std::os::unix::fs::MetadataExt;
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let builds = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = builds.hold("pkg", None).unwrap();
    file(&slot, "product");
    let inode = fs::metadata(slot.join("product")).unwrap().ino();
    builds.place("pkg", &record());
    let cache = dir.0.join("swift/cache/pkg").join(commit);
    for _ in 0..2 {
        builds.end_call();
        assert!(!slot.exists());
        assert_eq!(fs::metadata(cache.join("product")).unwrap().ino(), inode);
        assert_eq!(fs::read(cache.join("product")).unwrap(), b"built");
    }
    drop(builds);
}

#[test]
fn drop_discards_unplaced_slots_without_making_a_cache() {
    for (base, place) in [(Some("a".repeat(40)), false), (None, true)] {
        let dir = Sandbox::new();
        let builds = TestBuilds::new(&dir.0, &dir.0, base);
        let slot = builds.hold("pkg", None).unwrap();
        file(&slot, "product");
        if place { builds.place("pkg", &record()); }
        drop(builds);
        assert!(!slot.exists(), "place={place}");
        assert!(!dir.0.join("swift/cache/pkg").exists(), "place={place}");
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
    let slot = first.hold("pkg", None).unwrap();
    for path in ["arm64-apple-macosx/debug/Lib.build/x.o", "arm64-apple-macosx/debug/Modules/Lib.swiftmodule", "out/Intermediates.noindex/Pkg.build/Debug/LibTests-p.build/y.o", "out/Products/Debug/LibTests.xctest"] { file(&slot, path); }
    let original = record();
    first.place("pkg", &original);
    drop(first);
    let second = TestBuilds::new(&dir.0, &top_b, Some(d));
    let filled = second.hold("pkg", None).unwrap();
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
fn prune_removes_linked_products_of_a_changed_dependency() {
    let dir = Sandbox::new();
    git(&dir.0, &["init", "-q"]);
    let commit = "a".repeat(40);
    let mut original = record();
    original.targets.clear();
    for (name, files) in [
        ("Lib", vec![("wt:Sources/Lib/a.swift", "old")]),
        ("ToolCLI", vec![("wt:Sources/Lib/a.swift", "old"), ("wt:Sources/ToolCLI/main.swift", "c")]),
        ("tool", vec![("wt:Sources/Lib/a.swift", "old"), ("wt:Sources/tool/main.swift", "m")]),
        ("Other", vec![("wt:Sources/Other/o.swift", "o")]),
        ("ToolTests", vec![("wt:Sources/Lib/a.swift", "old"), ("wt:Sources/tool/main.swift", "m"), ("wt:Tests/ToolTests/t.swift", "t")]),
    ] {
        original.targets.insert(name.into(), Built {
            module: name.into(),
            files: files.into_iter().map(|(path, hash)| (path.into(), hash.into())).collect(),
        });
    }
    original.products = [("tool-cli".into(), vec!["ToolCLI".into()]), ("Other".into(), vec!["Other".into()])].into();
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg", None).unwrap();
    for path in [
        "arch/debug/tool-cli", "out/Products/Debug/tool-cli",
        "checkouts/dep/Sources/Lib/Lib.swift", "checkouts/dep/tool", "repositories/dep/Lib",
        "arch/debug/tool", "arch/debug/tool.product/Objects.LinkFileList", "arch/debug/Lib.build/a.o",
        "arch/debug/Other", "arch/debug/Other.build/o.o",
        "arch/debug/SamplePackageTests.xctest/Contents/MacOS/SamplePackageTests",
        "arch/debug/SamplePackageTests.product/Objects.LinkFileList",
        "out/Products/Debug/tool", "out/Products/Debug/Other", "checkouts/tool/Package.swift",
    ] { file(&slot, path); }
    first.place("pkg", &original);
    drop(first);
    let second = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let filled = second.hold("pkg", None).unwrap();
    let mut changed = original;
    for target in ["Lib", "tool", "ToolCLI", "ToolTests"] {
        changed.targets.get_mut(target).unwrap().files.insert("wt:Sources/Lib/a.swift".into(), "new".into());
    }
    assert_eq!(second.prune("pkg", &changed).unwrap(), ["Lib", "ToolCLI", "ToolTests", "tool"]);
    for (path, kept) in [
        ("arch/debug/tool-cli", false), ("out/Products/Debug/tool-cli", false),
        ("checkouts/dep/Sources/Lib/Lib.swift", true), ("checkouts/dep/tool", true), ("repositories/dep/Lib", true),
        ("arch/debug/tool", false), ("arch/debug/tool.product", false), ("arch/debug/Lib.build", false),
        ("out/Products/Debug/tool", false), ("arch/debug/SamplePackageTests.xctest", false),
        ("arch/debug/SamplePackageTests.product", false), ("arch/debug/Other", true),
        ("arch/debug/Other.build", true), ("out/Products/Debug/Other", true),
        ("checkouts/tool", true), (".cjin-lock", true),
    ] { assert_eq!(filled.join(path).exists(), kept, "{path}"); }
}

#[test]
fn prune_manifest_and_hyphenated_module_artifacts() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let mut original = record();
    original.targets.insert("A-B".into(), Built { module: "A_B".into(), ..Built::default() });
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg", None).unwrap();
    for path in ["arch/debug/A-B.build/x", "arch/debug/Modules/A_B.swiftmodule", "out/Intermediates.noindex/P.build/Debug/A-B-p.build/x", "out/Intermediates.noindex/P.build/Debug/A-B.build/x", "out/Intermediates.noindex/P.build/Debug/Other.build/x", "out/Products/Debug/A_B.swiftmodule/x", "out/Products/Debug/Other.swiftmodule/x", "Other.o", "arch/debug/Lib.build/x", "arch/debug/LibTests.build/x"] { file(&slot, path); }
    first.place("pkg", &original);
    drop(first);
    let second = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let filled = second.hold("pkg", None).unwrap();
    let mut changed = original;
    changed.manifest = "changed".into();
    assert_eq!(second.prune("pkg", &changed).unwrap(), ["A-B", "Lib", "LibTests"]);
    for (path, kept) in [("arch/debug/A-B.build", false), ("arch/debug/Modules/A_B.swiftmodule", false), ("out/Intermediates.noindex/P.build/Debug/A-B-p.build", false), ("out/Intermediates.noindex/P.build/Debug/A-B.build", false), ("out/Intermediates.noindex/P.build/Debug/Other.build", true), ("out/Products/Debug/A_B.swiftmodule", false), ("out/Products/Debug/Other.swiftmodule", true), ("Other.o", true), ("arch/debug/Lib.build", false), ("arch/debug/LibTests.build", false), (".cjin-lock", true)] { assert_eq!(filled.join(path).exists(), kept, "{path}"); }
    assert!(second.prune("pkg", &changed).unwrap().is_empty());
}

#[test]
fn place_records_once_and_evicts_only_oldest_valid_caches() {
    let dir = Sandbox::new();
    let cache = dir.0.join("swift/cache/pkg");
    let first_commit = "a".repeat(40);
    let first = TestBuilds::new(&dir.0, &dir.0, Some(first_commit.clone()));
    let slot = first.hold("pkg", None).unwrap();
    file(&slot, "product");
    let original = record();
    file(&cache, ".tmp-dead/.cjin-lock");
    file(&cache, ".tmp-live/.cjin-lock");
    let live = cache.join(".tmp-live/.cjin-lock");
    let _held = cjin_runner::HeldLock::try_hold(fs::File::open(&live).unwrap()).unwrap();
    first.place("pkg", &original);
    first.place("pkg", &original);
    drop(first);
    assert!(!cache.join(".tmp-dead").exists());
    assert!(live.is_file());
    assert!(cache.join(&first_commit).join(".cjin-lock").is_file());
    let marker = cache.join(&first_commit).join(".cjin-origin");
    let text = fs::read_to_string(&marker).unwrap();
    let mut expected = original.clone();
    expected.commit = first_commit.clone();
    assert_eq!(Record::from_json(&text), Some(expected));
    fs::File::open(&marker).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(1)).unwrap();
    let second_commit = "b".repeat(64);
    let second = TestBuilds::new(&dir.0, &dir.0, Some(second_commit.clone()));
    second.hold("pkg", None).unwrap();
    second.place("pkg", &original);
    drop(second);
    fs::File::open(cache.join(&second_commit).join(".cjin-origin")).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(2)).unwrap();
    for (name, marker) in [("F".repeat(40), true), ("c".repeat(40), false), (".tmp".into(), true)] {
        fs::create_dir(cache.join(&name)).unwrap();
        if marker { fs::write(cache.join(name).join(".cjin-origin"), "not a record").unwrap(); }
    }
    let third_commit = "d".repeat(40);
    let third = TestBuilds::new(&dir.0, &dir.0, Some(third_commit.clone()));
    third.hold("pkg", None).unwrap();
    third.place("pkg", &original);
    drop(third);
    fs::File::open(cache.join(&third_commit).join(".cjin-origin")).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(3)).unwrap();
    let fourth_commit = "e".repeat(40);
    let fourth = TestBuilds::new(&dir.0, &dir.0, Some(fourth_commit.clone()));
    fourth.hold("pkg", None).unwrap();
    fourth.place("pkg", &original);
    drop(fourth);
    for (name, kept) in [(first_commit, false), (second_commit, true), (third_commit, true), (fourth_commit, true), ("F".repeat(40), true), ("c".repeat(40), true), (".tmp".into(), true)] { assert_eq!(cache.join(&name).exists(), kept, "{name}"); }
}

#[test]
fn hold_refills_an_interrupted_slot() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg", None).unwrap();
    file(&slot, "product");
    first.place("pkg", &record());
    drop(first);
    fs::create_dir(&slot).unwrap();
    file(&slot, FILLING);
    file(&slot, "stray");

    let next = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let filled = next.hold("pkg", None).unwrap();
    assert!(filled.join("product").is_file());
    assert_eq!(fs::read(filled.join("product")).unwrap(), b"built");
    assert!(!filled.join("stray").exists());
    assert!(!filled.join(FILLING).exists());
    assert!(next.started("pkg").unwrap().contains(&format!("started from the cache of commit {commit}")));
}

#[cfg(unix)]
#[test]
fn hold_refills_after_filler_is_killed() {
    use std::{env, os::unix::process::ExitStatusExt, thread, time::Instant};
    let commit = "a".repeat(40);
    if let Some(root) = env::var_os("JIN_FILL_CHILD") {
        let sandbox = Path::new(&root);
        TestBuilds::new(sandbox, sandbox, Some(commit)).hold("pkg", None).unwrap();
        return;
    }
    let dir = Sandbox::new();
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg", None).unwrap();
    file(&slot, "product");
    first.place("pkg", &record());
    drop(first);
    let blocker = dir.0.join("swift/cache/pkg").join(&commit).join("blocker");
    assert!(Command::new("mkfifo").arg(&blocker).status().unwrap().success());
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--exact", thread::current().name().unwrap()])
        .env("JIN_FILL_CHILD", &dir.0).spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !slot.join(FILLING).exists() || !slot.join("blocker").is_file() {
        if let Some(status) = child.try_wait().unwrap() { panic!("filler exited before blocking: {status}"); }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("filler did not reach the FIFO");
        }
        thread::yield_now();
    }
    child.kill().unwrap();
    assert_eq!(child.wait().unwrap().signal(), Some(9));
    fs::remove_file(slot.join(".cjin-lock")).unwrap();
    file(&slot, "stray");
    fs::remove_file(blocker).unwrap();
    let next = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let filled = next.hold("pkg", None).unwrap();
    assert!(filled.join("product").is_file());
    assert_eq!(fs::read(filled.join("product")).unwrap(), b"built");
    assert!(!filled.join("stray").exists());
    assert!(!filled.join("blocker").exists());
    assert!(!filled.join(FILLING).exists());
    assert!(next.started("pkg").unwrap().contains(&format!("started from the cache of commit {commit}")));
}

#[test]
fn hold_without_base_does_not_fill_or_place() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg", None).unwrap();
    file(&slot, "product");
    first.place("pkg", &record());
    drop(first);
    let second = TestBuilds::new(&dir.0, &dir.0, None);
    let empty = second.hold("pkg", None).unwrap();
    assert_eq!(fs::read_dir(&empty).unwrap().count(), 1);
    assert!(!empty.join("product").exists());
    assert!(second.started("pkg").unwrap().contains("had no cache to start from: no base was given"));
    let other = second.hold("other", None).unwrap();
    file(&other, "product");
    second.place("other", &record());
    assert!(!dir.0.join("swift/cache/other").exists());
}
