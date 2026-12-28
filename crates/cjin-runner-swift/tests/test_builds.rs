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
fn working_folders_are_per_package_and_run() {
    let dir = Sandbox::new();
    git(&dir.0, &["init", "-q"]);
    let first = TestBuilds::new(&dir.0, &dir.0, None);
    let second = TestBuilds::new(&dir.0, &dir.0, None);
    let a = first.hold("pkg").unwrap();
    let b = first.hold("other").unwrap();
    let c = second.hold("pkg").unwrap();
    assert_eq!(first.hold("pkg").unwrap(), a);
    assert_ne!(a, b);
    assert_ne!(a, c);
    for path in [&a, &b, &c] {
        assert_eq!(path.parent().unwrap(), dir.0.join(".git/ccjin"));
        assert!(path.parent().unwrap().join(format!("{}.cjin-lock", path.file_name().unwrap().to_string_lossy())).is_file());
        assert!(!path.join(".cjin-lock").exists());
    }
    drop(first);
    assert!(!a.exists() && !b.exists() && c.is_dir());
}

#[test]
fn linked_checkout_uses_its_own_git_directory() {
    let dir = Sandbox::new();
    let main = dir.0.join("main");
    let linked = dir.0.join("linked");
    git(&dir.0, &["init", "-q", "main"]);
    git(&main, &["commit", "-q", "--allow-empty", "-m", "first"]);
    git(&main, &["worktree", "add", "--detach", linked.to_str().unwrap()]);
    let git_dir = PathBuf::from(git(&linked, &["rev-parse", "--absolute-git-dir"]));
    let run = TestBuilds::new(&dir.0, &linked, None);
    let scratch = run.hold("pkg").unwrap();
    assert_eq!(scratch.parent().unwrap(), git_dir.join("ccjin"));
    drop(run);
    assert!(!scratch.exists());
}

#[test]
fn working_folder_fallbacks() {
    let dir = Sandbox::new();
    git(&dir.0, &["init", "-q"]);
    file(&dir.0, ".git/ccjin");
    let build = dir.0.join(".build");
    fs::write(dir.0.join(".gitignore"), ".build/ccjin-*/\n.build/ccjin-*.cjin-lock\n").unwrap();
    fs::create_dir_all(build.join("ccjin-dead")).unwrap();
    fs::create_dir_all(build.join("product")).unwrap();
    file(&build, "ccjin-dead.cjin-lock");
    file(&build, "product.cjin-lock");
    let run = TestBuilds::new(&dir.0, &dir.0, None);
    let path = run.hold("pkg").unwrap();
    assert_eq!(path.parent().unwrap(), build);
    let name = path.file_name().unwrap().to_str().unwrap().to_owned();
    assert!(name.starts_with("ccjin-"));
    git(&dir.0, &["check-ignore", "-q", "--", &format!(".build/{name}/")]);
    git(&dir.0, &["check-ignore", "-q", "--", &format!(".build/{name}.cjin-lock")]);
    assert!(!build.join("ccjin-dead").exists());
    assert!(build.join("product").is_dir());
    drop(run);
    assert!(!path.exists());
    fs::write(dir.0.join(".gitignore"), ".build/ccjin-*/\n").unwrap();
    let run = TestBuilds::new(&dir.0, &dir.0, None);
    assert_eq!(run.hold("pkg").unwrap().parent().unwrap(), dir.0.join("swift/work"));
    drop(run);
    fs::write(dir.0.join(".gitignore"), "!.build/\n!.build/*\n").unwrap();
    let run = TestBuilds::new(&dir.0, &dir.0, None);
    assert_eq!(run.hold("pkg").unwrap().parent().unwrap(), dir.0.join("swift/work"));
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
    for (path, kept) in [("arm64-apple-macosx/debug/Lib.build", false), ("arm64-apple-macosx/debug/Modules/Lib.swiftmodule", false), ("out/Intermediates.noindex/Pkg.build/Debug/LibTests-p.build", true), ("out/Products/Debug/LibTests.xctest", true), (".cjin-lock", false)] { assert_eq!(filled.join(path).exists(), kept, "{path}"); }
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
    original.products = [
        ("tool-cli".into(), vec!["ToolCLI".into()]), ("Other".into(), vec!["Other".into()]),
        ("mixed".into(), vec!["Other".into(), "Lib".into()]),
    ].into();
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    for path in [
        "arch/debug/tool-cli", "out/Products/Debug/tool-cli",
        "checkouts/dep/Sources/Lib/Lib.swift", "checkouts/dep/tool", "repositories/dep/Lib",
        "arch/debug/tool", "arch/debug/tool.product/Objects.LinkFileList", "arch/debug/Lib.build/a.o",
        "arch/debug/Other", "arch/debug/Other.build/o.o",
        "arch/debug/SamplePackageTests.xctest/Contents/MacOS/SamplePackageTests",
        "arch/debug/SamplePackageTests.product/Objects.LinkFileList",
        "out/Products/Debug/tool", "out/Products/Debug/Other", "checkouts/tool/Package.swift",
        "arch/debug/mixed", "out/Products/Debug/mixed",
    ] { file(&slot, path); }
    first.place("pkg", &original);
    drop(first);
    let second = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let filled = second.hold("pkg").unwrap();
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
        ("checkouts/tool", true), (".cjin-lock", false),
        ("arch/debug/mixed", false), ("out/Products/Debug/mixed", false),
    ] { assert_eq!(filled.join(path).exists(), kept, "{path}"); }
}

#[cfg(target_os = "macos")]
#[test]
fn prune_faults_on_failed_stale_removal() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let original = record();
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    for path in ["arch/debug/Lib.build/x", "arch/debug/LibTests.build/y"] {
        file(&slot, path);
    }
    first.place("pkg", &original);
    let second = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let filled = second.hold("pkg").unwrap();
    let target = filled.join("arch/debug/Lib.build");
    let protected = target.join("x");
    let mut changed = original;
    changed.manifest = "changed".into();
    assert!(Command::new("/usr/bin/chflags").arg("uchg").arg(&protected).status().unwrap().success());

    let result = second.prune("pkg", &changed);
    let other_exists = filled.join("arch/debug/LibTests.build").exists();
    let lines = cjin_runner::take_removal_lines();
    assert!(Command::new("/usr/bin/chflags").arg("nouchg").arg(&protected).status().unwrap().success());

    assert!(result.is_err(), "{result:?}");
    let error = result.unwrap_err().to_string();
    let prefix = format!("could not remove {}: ", target.display());
    assert!(error.starts_with(&prefix), "{error}");
    assert!(error.contains(&std::io::Error::from_raw_os_error(1).to_string()), "{error}");
    assert!(!other_exists);
    assert!(!lines.iter().any(|line| line.starts_with(&prefix)), "{lines:?}");
}

#[cfg(target_os = "macos")]
#[test]
fn prune_reports_failed_removal_over_a_later_read_error() {
    use std::os::unix::fs::PermissionsExt;

    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let original = record();
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    file(&slot, "arch/debug/Lib.build/x");
    first.place("pkg", &original);
    let second = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let filled = second.hold("pkg").unwrap();
    let target = filled.join("arch/debug/Lib.build");
    let protected = target.join("x");
    for index in 0..16 {
        file(&filled, &format!("arch/debug/u{index}/x"));
    }
    let stale_names = ["LibTests.build", "Lib-p.build", "Lib.xctest", "LibTests-p.build", "LibTests.xctest"];
    for name in stale_names {
        file(&filled, &format!("arch/debug/{name}/x"));
    }
    let debug = filled.join("arch/debug");
    let listing: Vec<_> = fs::read_dir(&debug).unwrap()
        .map(|entry| entry.unwrap().file_name()).collect();
    let position = listing.iter().position(|name| name == "Lib.build").unwrap();
    let (stale, candidate) = (position + 1..listing.len())
        .filter(|&index| stale_names.iter().any(|name| listing[index] == *name))
        .find_map(|stale| (stale + 1..listing.len())
            .find(|&index| listing[index].to_string_lossy().starts_with('u'))
            .map(|candidate| (stale, candidate)))
        .unwrap_or_else(|| panic!("no stale entry then candidate after Lib.build: {listing:?}"));
    assert!(position < stale && stale < candidate, "{listing:?}");
    let removed = debug.join(&listing[stale]);
    let unreadable = debug.join(&listing[candidate]);
    let mut changed = original;
    changed.manifest = "changed".into();
    let denied = fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000));
    let locked = Command::new("/usr/bin/chflags").arg("uchg").arg(&protected).status();

    let result = second.prune("pkg", &changed);
    let lines = cjin_runner::take_removal_lines();
    let read_failed = fs::read_dir(&unreadable).is_err();
    let restored = fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o755));
    let unlocked = Command::new("/usr/bin/chflags").arg("nouchg").arg(&protected).status();
    assert!(restored.is_ok(), "{restored:?}");
    assert!(unlocked.unwrap().success());
    assert!(denied.is_ok(), "{denied:?}");
    assert!(locked.unwrap().success());
    assert!(read_failed, "{} was readable", unreadable.display());
    assert!(!removed.exists(), "{} was not reached", removed.display());

    assert!(result.is_err(), "{result:?}");
    let error = result.unwrap_err().to_string();
    let prefix = format!("could not remove {}: ", target.display());
    assert!(error.starts_with(&prefix), "{error}");
    assert!(error.contains(&std::io::Error::from_raw_os_error(1).to_string()), "{error}");
    assert!(!error.contains(&std::io::Error::from_raw_os_error(13).to_string()), "{error}");
    assert!(!lines.iter().any(|line| line.starts_with(&prefix)), "{lines:?}");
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
    for (path, kept) in [("arch/debug/A-B.build", false), ("arch/debug/Modules/A_B.swiftmodule", false), ("out/Intermediates.noindex/P.build/Debug/A-B-p.build", false), ("out/Intermediates.noindex/P.build/Debug/A-B.build", false), ("out/Intermediates.noindex/P.build/Debug/Other.build", true), ("out/Products/Debug/A_B.swiftmodule", false), ("out/Products/Debug/Other.swiftmodule", true), ("Other.o", true), ("arch/debug/Lib.build", false), ("arch/debug/LibTests.build", false), (".cjin-lock", false)] { assert_eq!(filled.join(path).exists(), kept, "{path}"); }
    assert!(second.prune("pkg", &changed).unwrap().is_empty());
}

#[test]
fn place_leaves_the_module_cache_out_of_the_cache() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    for path in [
        "out/ModuleCache.noindex/Session.modulevalidation",
        "out/ModuleCache.noindex/ABC/Lib-1.pcm",
        "arch/debug/Lib.build/x",
        "out/Products/Debug/LibTests.xctest",
        "arch/debug/deep/Session.modulevalidation",
    ] {
        file(&slot, path);
    }
    first.place("pkg", &record());
    let cache = dir.0.join("swift/cache/pkg").join(&commit);
    assert!(cache.join(".cjin-origin").is_file());
    assert!(!cache.join("out/ModuleCache.noindex").exists());
    assert!(!cache.join("arch/debug/deep/Session.modulevalidation").exists());
    assert!(cache.join("arch/debug/deep").is_dir());
    assert!(cache.join("arch/debug/Lib.build/x").is_file());
    assert!(cache.join("out/Products/Debug/LibTests.xctest").is_file());
    assert!(slot.join("out/ModuleCache.noindex/Session.modulevalidation").is_file());
}

#[test]
fn prune_removes_the_module_cache_from_a_copy_with_nothing_stale() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let original = record();
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    for path in ["arch/debug/Lib.build/x", "out/Products/Debug/LibTests.xctest", "out/Products/Debug/PkgPackageTests.xctest"] {
        file(&slot, path);
    }
    first.place("pkg", &original);
    let second = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let filled = second.hold("pkg").unwrap();
    for path in [
        "out/ModuleCache.noindex/Session.modulevalidation",
        "out/ModuleCache.noindex/ABC/Lib-1.pcm",
        "arch/debug/deep/Session.modulevalidation",
    ] {
        file(&filled, path);
    }
    assert!(second.prune("pkg", &original).unwrap().is_empty());
    assert!(!filled.join("out/ModuleCache.noindex").exists());
    assert!(!filled.join("arch/debug/deep/Session.modulevalidation").exists());
    assert!(filled.join("arch/debug/deep").is_dir());
    assert!(filled.join("arch/debug/Lib.build/x").is_file());
    assert!(filled.join("out/Products/Debug/LibTests.xctest").is_file());
    assert!(filled.join("out/Products/Debug/PkgPackageTests.xctest").is_file());
}

#[cfg(target_os = "macos")]
#[test]
fn prune_faults_naming_a_module_cache_it_cannot_remove() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let original = record();
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    for path in ["arch/debug/Lib.build/x", "out/Products/Debug/LibTests.xctest"] {
        file(&slot, path);
    }
    first.place("pkg", &original);
    let second = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let filled = second.hold("pkg").unwrap();
    file(&filled, "out/ModuleCache.noindex/Session.modulevalidation");
    let target = filled.join("out/ModuleCache.noindex");
    let protected = target.join("Session.modulevalidation");
    assert!(Command::new("/usr/bin/chflags").arg("uchg").arg(&protected).status().unwrap().success());
    let result = second.prune("pkg", &original);
    let lines = cjin_runner::take_removal_lines();
    assert!(Command::new("/usr/bin/chflags").arg("nouchg").arg(&protected).status().unwrap().success());
    assert!(result.is_err(), "{result:?}");
    let error = result.unwrap_err().to_string();
    let prefix = format!("could not remove {}: ", target.display());
    assert!(error.starts_with(&prefix), "{error}");
    assert!(error.contains(&std::io::Error::from_raw_os_error(1).to_string()), "{error}");
    assert!(!lines.iter().any(|line| line.starts_with(&prefix)), "{lines:?}");
}

#[test]
fn pending_build_is_placed_when_the_builds_end() {
    let dir = Sandbox::new();
    git(&dir.0, &["init", "-q"]);
    git(&dir.0, &["commit", "-q", "--allow-empty", "-m", "C"]);
    let commit = git(&dir.0, &["rev-parse", "HEAD"]);
    let cache = dir.0.join("swift/cache/pkg").join(&commit);
    let builds = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let slot = builds.hold("pkg").unwrap();
    file(&slot, "product");
    builds.pend("pkg", &record());
    assert!(!cache.exists());
    drop(builds);
    assert!(cache.join(".cjin-origin").is_file());
    assert!(cache.join("product").is_file());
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
    fs::create_dir_all(cache.join(".tmp-dead")).unwrap();
    fs::create_dir_all(cache.join(".tmp-live")).unwrap();
    file(&cache, ".tmp-dead.cjin-lock");
    file(&cache, ".tmp-live.cjin-lock");
    let live = cache.join(".tmp-live.cjin-lock");
    let _held = cjin_runner::HeldLock::try_hold(fs::File::open(&live).unwrap()).unwrap();
    first.place("pkg", &original);
    assert!(!cache.join(".tmp-dead").exists());
    assert!(!cache.join(".tmp-dead.cjin-lock").exists());
    assert!(cache.join(".tmp-live").is_dir());
    assert!(live.is_file());
    assert!(!cache.join(&first_commit).join(".cjin-lock").exists());
    assert!(!cache.join(format!("{first_commit}.cjin-lock")).exists());
    let locks: Vec<_> = fs::read_dir(&cache).unwrap().map(|e| e.unwrap().file_name()).filter(|name| name.to_string_lossy().ends_with(".cjin-lock")).collect();
    assert_eq!(locks, [std::ffi::OsString::from(".tmp-live.cjin-lock")]);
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
    fs::File::options().write(true).open(&marker).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(1)).unwrap();
    let second_commit = commit();
    let second = TestBuilds::new(&dir.0, &dir.0, Some(second_commit.clone()));
    second.hold("pkg").unwrap();
    second.place("pkg", &original);
    fs::File::options().write(true).open(cache.join(&second_commit).join(".cjin-origin")).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(2)).unwrap();
    for (name, marker) in [("F".repeat(40), true), ("c".repeat(40), false), (".tmp".into(), true)] {
        fs::create_dir(cache.join(&name)).unwrap();
        if marker { fs::write(cache.join(name).join(".cjin-origin"), "not a record").unwrap(); }
    }
    let third_commit = commit();
    let third = TestBuilds::new(&dir.0, &dir.0, Some(third_commit.clone()));
    third.hold("pkg").unwrap();
    third.place("pkg", &original);
    fs::File::options().write(true).open(cache.join(&third_commit).join(".cjin-origin")).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(3)).unwrap();
    let fourth_commit = commit();
    let fourth = TestBuilds::new(&dir.0, &dir.0, Some(fourth_commit.clone()));
    fourth.hold("pkg").unwrap();
    fourth.place("pkg", &original);
    for (name, kept) in [(first_commit, false), (second_commit, true), (third_commit, true), (fourth_commit, true), ("F".repeat(40), true), ("c".repeat(40), true), (".tmp".into(), true)] { assert_eq!(cache.join(&name).exists(), kept, "{name}"); }
}

#[test]
fn hold_refills_an_interrupted_working_folder() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    file(&slot, "product");
    first.place("pkg", &record());
    drop(first);
    assert!(!slot.exists());
    fs::create_dir(&slot).unwrap();
    fs::write(slot.parent().unwrap().join(format!("{}.cjin-lock", slot.file_name().unwrap().to_string_lossy())), []).unwrap();
    fs::write(slot.join(FILLING), []).unwrap();
    file(&slot, "stray");

    let next = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let fresh = next.hold("pkg").unwrap();
    assert_ne!(fresh, slot);
    assert!(!slot.exists());
    assert!(!fresh.join("stray").exists());
    assert!(!fresh.join(FILLING).exists());
    assert!(fresh.join("product").is_file());
    assert!(next.started("pkg").unwrap().contains(&format!("started from the cache of commit {commit}")));
}

#[cfg(unix)]
#[test]
fn hold_refills_working_folder_after_filler_is_killed() {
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
    assert!(!slot.exists());
    let blocker = dir.0.join("swift/cache/pkg").join(&commit).join("blocker");
    assert!(Command::new("mkfifo").arg(&blocker).status().unwrap().success());
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--exact", thread::current().name().unwrap()])
        .env("JIN_FILL_CHILD", &dir.0)
        .spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    let slot = loop {
        if let Some(path) = fs::read_dir(dir.0.join("swift/work")).unwrap().flatten().map(|e| e.path())
            .find(|path| path.join(FILLING).exists() && path.join("blocker").is_file()) {
            break path;
        }
        if let Some(status) = child.try_wait().unwrap() {
            panic!("filler exited before blocking on the FIFO: {status}");
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("filler did not reach the FIFO within 30 seconds");
        }
        thread::yield_now();
    };
    child.kill().unwrap();
    assert_eq!(child.wait().unwrap().signal(), Some(9));
    assert!(slot.join(FILLING).exists());
    fs::remove_file(blocker).unwrap();

    let next = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let fresh = next.hold("pkg").unwrap();
    assert_ne!(fresh, slot);
    assert!(!slot.exists());
    assert!(!fresh.join(FILLING).exists());
    assert!(!fresh.join("blocker").exists());
    assert_eq!(fs::read(fresh.join("product")).unwrap(), b"built");
    assert!(next.started("pkg").unwrap().contains(&format!("started from the cache of commit {commit}")));
}

#[test]
fn fill_leaves_the_module_cache_of_an_old_cache_out_of_the_copy() {
    let dir = Sandbox::new();
    let commit = "a".repeat(40);
    let first = TestBuilds::new(&dir.0, &dir.0, Some(commit.clone()));
    let slot = first.hold("pkg").unwrap();
    file(&slot, "arch/debug/Lib.build/x");
    file(&slot, "out/Products/Debug/LibTests.xctest");
    first.place("pkg", &record());
    let mut packages = fs::read_dir(dir.0.join("swift/cache")).unwrap();
    let cache = packages.next().unwrap().unwrap().path().join(&commit);
    assert!(packages.next().is_none());
    assert!(cache.is_dir());
    file(&cache, "out/ModuleCache.noindex/Session.modulevalidation");
    file(&cache, "out/ModuleCache.noindex/ABC/Lib-1.pcm");
    let second = TestBuilds::new(&dir.0, &dir.0, Some(commit));
    let filled = second.hold("pkg").unwrap();
    assert!(!filled.join("out/ModuleCache.noindex").exists());
    assert!(filled.join("out/Products/Debug/LibTests.xctest").is_file());
    assert!(filled.join("arch/debug/Lib.build/x").is_file());
    assert!(second.started("pkg").unwrap().contains("started from the cache of commit"));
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
    assert_eq!(fs::read_dir(&empty).unwrap().count(), 0);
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
    let cjin_runner::StepFault::Tool(met) = second.hold("pkg").unwrap_err() else { panic!("expected a git failure") };
    assert!(met.cause.starts_with("git cat-file -e"), "{}", met.cause);
    assert_eq!(met.fault.reason, "git");
    assert_eq!(met.fault.slower_path, "the same command once git answers");
}
