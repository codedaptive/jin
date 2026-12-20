// codechi:test zit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::RowSource;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use std::{collections::BTreeSet, fs, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::Command, time::{Duration, Instant, UNIX_EPOCH}};
use store_memory::Memory;

fn git(top: &Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(top).args(args)
        .env("GIT_AUTHOR_NAME", "Fixture").env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture").env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn fixture(root: &Path) -> (PathBuf, PathBuf, PathBuf, String) {
    let root = root.canonicalize().unwrap();
    let a = root.join("a");
    let b = root.join("b");
    let state = root.join("state");
    fs::create_dir_all(a.join(".cargo")).unwrap();
    fs::create_dir_all(&state).unwrap();
    let bin = Path::new(env!("CARGO")).parent().unwrap();
    fs::write(a.join(".cargo/config.toml"), format!("[net]\noffline=true\n[build]\nrustc='{}'\nrustdoc='{}'\nrustc-wrapper='/usr/bin/false'\njobs=1\n[profile.test]\ndebug=0\nincremental=false\n", bin.join("rustc").display(), bin.join("rustdoc").display())).unwrap();
    fs::write(a.join("Cargo.toml"), "[workspace]\nmembers=['one','two']\nresolver='2'\n").unwrap();
    fs::write(a.join(".gitignore"), "/target\n").unwrap();
    for name in ["one", "two"] {
        fs::create_dir_all(a.join(name).join("src")).unwrap();
        fs::write(a.join(name).join("Cargo.toml"), format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2021'\n")).unwrap();
        fs::write(a.join(name).join("src/lib.rs"), "pub fn value() -> u32 { 1 }\n#[test] fn works() { assert_eq!(value(), 1); }\n").unwrap();
    }
    fs::write(a.join("one/build.rs"), "fn main() { println!(\"cargo:rerun-if-changed=build.rs\"); std::fs::write(std::path::Path::new(&std::env::var(\"OUT_DIR\").unwrap()).join(\"generated.rs\"), \"pub const GENERATED: u32 = 1;\").unwrap(); }\n").unwrap();
    fs::write(a.join("one/src/lib.rs"), "include!(concat!(env!(\"OUT_DIR\"), \"/generated.rs\"));\n#[test] fn works() { assert_eq!(GENERATED, 1); }\n").unwrap();
    git(&a, &["init", "-q"]);
    git(&a, &["add", "."]);
    git(&a, &["commit", "-qm", "fixture"]);
    let sha = git(&a, &["rev-parse", "HEAD"]);
    git(&a, &["worktree", "add", "--detach", b.to_str().unwrap(), &sha]);
    (a, b, state, sha)
}

fn rerun_with_cargo(test: &str) -> bool {
    if std::env::var_os("JIN_BUILD_CACHE_CHILD").is_some() { return false; }
    let out = Command::new(std::env::current_exe().unwrap()).args(["--exact", test])
        .env("JIN_BUILD_CACHE_CHILD", "1").env("CARGO", env!("CARGO")).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("1 passed"), "{out:?}");
    true
}

fn build(top: &Path, state: &Path, sha: Option<&str>, store: Option<&Memory>) -> (Vec<String>, Vec<cjin_rows::Row>) {
    build_result(top, state, sha, store).unwrap()
}

fn build_result(top: &Path, state: &Path, sha: Option<&str>, store: Option<&Memory>) -> Result<(Vec<String>, Vec<cjin_rows::Row>), cjin_runner::ListingError> {
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into(), "two".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(top);
    let tracked: BTreeSet<String> = ["one/src/lib.rs", "one/build.rs", "two/src/lib.rs", "one/Cargo.toml", "two/Cargo.toml", "Cargo.toml", ".cargo/config.toml"].into_iter().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let ctx = Execution { config: &config, evaluator: &evaluator, state, tracer: &tracer, tracked: &tracked, events: None, tools: None };
    let mut runner = Cargo::new(ctx);
    if let Some(store) = store { runner = runner.with_build_reads(store); }
    if let Some(sha) = sha { runner = runner.with_base(Some(sha.to_owned())); }
    runner.prebuild_cargo(&["one".into(), "two".into()]);
    let mut rows = runner.list(&config.runners[0], "one")?.rows;
    rows.extend(runner.list(&config.runners[0], "two")?.rows);
    Ok((runner.notes(), rows))
}

fn artifact(target: &Path, package: &str) -> PathBuf {
    let path = target.join(format!("debug/lib{package}.rlib"));
    assert!(path.is_file(), "{}", path.display());
    path
}

fn work_folder(state: &Path) -> PathBuf {
    state.join("cargo-work")
}

fn workspace_cache(state: &Path) -> PathBuf {
    let entries: Vec<_> = fs::read_dir(state.join("cargo-cache")).unwrap().map(|e| e.unwrap().path()).collect();
    assert_eq!(entries.len(), 1);
    entries[0].clone()
}

fn build_note(notes: &[String], expected: &str) {
    let found: Vec<_> = notes.iter().filter(|s| s.starts_with("cargo: this build ")).collect();
    assert_eq!(found.len(), 1, "{notes:?}");
    assert_eq!(found[0], expected);
}

#[test]
fn build_cache_reuses_and_verifies_ancestor_builds() {
    if rerun_with_cargo("build_cache_reuses_and_verifies_ancestor_builds") { return; }
    for (case, old_input) in [("changed", false), ("older_input", true)] {
        let dir = tempfile::tempdir().unwrap();
        let (a, b, state, c1) = fixture(dir.path());
        let store = Memory::default();
        let (notes, _) = build(&a, &state, Some(&c1), Some(&store));
        build_note(&notes, &format!("cargo: this build started from no Cargo build cache (base {c1})."));
        assert!(!a.join("target").exists(), "{case}");
        let input = b.join("two/src/lib.rs");
        fs::write(&input, "pub fn value() -> u32 { 2 }\n#[test] fn works() { assert_eq!(value(), 2); }\n").unwrap();
        git(&b, &["add", "two/src/lib.rs"]);
        git(&b, &["commit", "-qm", "change two"]);
        let c2 = git(&b, &["rev-parse", "HEAD"]);
        if old_input {
            fs::File::open(&input).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(1_000_000_000)).unwrap();
        }
        let (notes, rows) = build(&b, &state, Some(&c2), Some(&store));
        build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {c1} (base {c2})."));
        assert!(!b.join("target").exists(), "{case}");
        let cached = workspace_cache(&state).join(&c1);
        let built = &work_folder(&state);
        assert_eq!(fs::metadata(artifact(built, "one")).unwrap().modified().unwrap(), fs::metadata(artifact(&cached, "one")).unwrap().modified().unwrap(), "{case}");
        assert_ne!(fs::read(artifact(built, "two")).unwrap(), fs::read(artifact(&cached, "two")).unwrap(), "{case}");
        assert!(rows.contains(&evaluator_row(&b, "two/src/lib.rs")), "{case}: {rows:?}");
        assert!(rows.iter().all(|r| !r.name.starts_with(a.to_str().unwrap())), "{case}: {rows:?}");
    }
}

fn rlib_mtimes(dir: &Path) -> std::collections::BTreeMap<PathBuf, std::time::SystemTime> {
    fs::read_dir(dir).unwrap().map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "rlib"))
        .map(|p| (p.clone(), fs::metadata(p).unwrap().modified().unwrap())).collect()
}

#[test]
fn worktrees_share_fresh_builds_and_reads() {
    if rerun_with_cargo("worktrees_share_fresh_builds_and_reads") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, sha) = fixture(dir.path());
    let store = Memory::default();
    build(&a, &state, Some(&sha), Some(&store));
    let debug = work_folder(&state).join("debug");
    let before = rlib_mtimes(&debug);
    let before_deps = rlib_mtimes(&debug.join("deps"));
    assert!(!before.is_empty());
    assert!(!before_deps.is_empty());
    for name in ["one", "two"] {
        let prefix = format!("{name}-");
        assert!(fs::read_dir(debug.join("deps")).unwrap().any(|entry| {
            let path = entry.unwrap().path();
            let file = path.file_name().unwrap().to_string_lossy();
            file.strip_prefix(&prefix).is_some_and(|hash| hash.len() == 16 && hash.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)))
                && path.is_file() && fs::metadata(&path).unwrap().permissions().mode() & 0o111 != 0
        }), "missing harness {name}");
        assert!(!debug.join(name).is_file());
    }
    let (_, rows) = build(&b, &state, Some(&sha), Some(&store));
    assert_eq!(rlib_mtimes(&debug), before);
    assert_eq!(rlib_mtimes(&debug.join("deps")), before_deps);
    assert!(rows.contains(&evaluator_row(&b, "two/src/lib.rs")), "{rows:?}");
    assert!(rows.iter().all(|row| !row.name.starts_with(a.to_str().unwrap())), "{rows:?}");
}

fn deps_rlib(target: &Path, package: &str) -> PathBuf {
    let prefix = format!("lib{package}-");
    let paths: Vec<_> = fs::read_dir(target.join("debug/deps")).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rlib")
            && path.file_name().unwrap().to_string_lossy().starts_with(&prefix)).collect();
    assert_eq!(paths.len(), 1, "{paths:?}");
    paths[0].clone()
}

fn other_file_mtimes(target: &Path) -> std::collections::BTreeMap<PathBuf, std::time::SystemTime> {
    fn visit(target: &Path, dir: &Path, files: &mut std::collections::BTreeMap<PathBuf, std::time::SystemTime>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy();
            if name.starts_with("two-") || name.starts_with("libtwo-") || name == "libtwo.rlib" || name == "libtwo.d" {
                continue;
            }
            if path.is_dir() {
                visit(target, &path, files);
            } else {
                files.insert(path.strip_prefix(target).unwrap().to_path_buf(), fs::metadata(&path).unwrap().modified().unwrap());
            }
        }
    }
    let mut files = std::collections::BTreeMap::new();
    visit(target, target, &mut files);
    files
}

#[test]
fn worktrees_on_different_content_rebuild_only_the_changed_package() {
    if rerun_with_cargo("worktrees_on_different_content_rebuild_only_the_changed_package") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, c1) = fixture(dir.path());
    let store = Memory::default();
    build(&a, &state, Some(&c1), Some(&store));
    let target = work_folder(&state);
    assert!(target.join("debug/deps").is_dir(), "build artifacts must be in {}", target.display());
    let one = deps_rlib(&target, "one");
    let one_mtime = fs::metadata(&one).unwrap().modified().unwrap();
    let a_bytes = fs::read(deps_rlib(&target, "two")).unwrap();
    let unchanged = other_file_mtimes(&target);
    let input = b.join("two/src/lib.rs");
    fs::write(&input, "pub fn value() -> u32 { 2 }\n#[test] fn works() { assert_eq!(value(), 2); }\n").unwrap();
    git(&b, &["add", "two/src/lib.rs"]);
    git(&b, &["commit", "-qm", "change two"]);
    let c2 = git(&b, &["rev-parse", "HEAD"]);
    let mut b_bytes = None;
    for (label, top, other, sha) in [("b", &b, &a, &c2), ("a", &a, &b, &c1), ("b again", &b, &a, &c2)] {
        if top == &b {
            fs::File::open(&input).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(1_000_000_000)).unwrap();
        }
        let (_, rows) = build(top, &state, Some(sha), Some(&store));
        assert_eq!(fs::metadata(&one).unwrap().modified().unwrap(), one_mtime, "{label}");
        assert_eq!(other_file_mtimes(&target), unchanged, "{label}");
        let two = fs::read(deps_rlib(&target, "two")).unwrap();
        if top == &a {
            assert_eq!(two, a_bytes, "{label}");
        } else if let Some(expected) = &b_bytes {
            assert_eq!(&two, expected, "{label}");
        } else {
            assert_ne!(two, a_bytes, "{label}");
            b_bytes = Some(two);
        }
        assert!(rows.contains(&evaluator_row(top, "two/src/lib.rs")), "{label}: {rows:?}");
        assert!(rows.iter().all(|row| !row.name.starts_with(other.to_str().unwrap())), "{label}: {rows:?}");
    }
}

#[test]
fn independent_workspaces_share_the_repository_target() {
    if rerun_with_cargo("independent_workspaces_share_the_repository_target") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, _) = fixture(dir.path());
    fs::create_dir_all(a.join("three/src")).unwrap();
    fs::write(a.join("three/Cargo.toml"), "[package]\nname='three'\nversion='0.1.0'\nedition='2021'\n[workspace]\n").unwrap();
    fs::write(a.join("three/src/lib.rs"), "pub fn value() -> u32 { 3 }\n#[test] fn works() { assert_eq!(value(), 3); }\n").unwrap();
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into(), "three".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&a);
    let tracked: BTreeSet<String> = ["one/src/lib.rs", "one/build.rs", "one/Cargo.toml", "Cargo.toml", "three/src/lib.rs", "three/Cargo.toml"]
        .into_iter().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None, tools: None };
    let runner = Cargo::new(ctx);
    runner.prebuild_cargo(&["one".into(), "three".into()]);
    let one = runner.list(&config.runners[0], "one").unwrap();
    let three = runner.list(&config.runners[0], "three").unwrap();
    assert!(one.rows.contains(&evaluator_row(&a, "one/src/lib.rs")));
    assert!(three.rows.contains(&evaluator_row(&a, "three/src/lib.rs")));
    let target = work_folder(&state);
    assert!(target.join("debug/deps").is_dir(), "workspaces must build in {}", target.display());
    assert!(deps_rlib(&target, "one").is_file());
    assert!(deps_rlib(&target, "three").is_file());
}

fn hold_work_folder(state: &Path) -> cjin_runner::HeldLock {
    let target = work_folder(state);
    fs::create_dir_all(&target).unwrap();
    let file = fs::File::options().read(true).write(true).create(true).truncate(false).open(target.join(".cjin-lock")).unwrap();
    cjin_runner::HeldLock::try_hold(file).unwrap()
}

#[test]
fn a_second_build_waits_for_the_shared_target_lock() {
    if rerun_with_cargo("a_second_build_waits_for_the_shared_target_lock") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (_, b, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let lock = hold_work_folder(&state);
    let target = work_folder(&state);
    std::thread::scope(|scope| {
        let thread = scope.spawn(|| build(&b, &state, Some(&sha), Some(&store)));
        std::thread::sleep(Duration::from_secs(2));
        let finished = thread.is_finished();
        let built_while_locked = target.join("debug/deps").exists();
        drop(lock);
        let (_, rows) = thread.join().unwrap();
        assert!(!finished, "build finished while target was locked");
        assert!(!built_while_locked, "build wrote artifacts while target was locked");
        assert!(rows.contains(&evaluator_row(&b, "two/src/lib.rs")), "{rows:?}");
    });
}

#[test]
fn waiting_for_the_shared_target_lock_honours_the_invocation_bound() {
    if rerun_with_cargo("waiting_for_the_shared_target_lock_honours_the_invocation_bound") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (_, b, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let _lock = hold_work_folder(&state);
    let target = work_folder(&state);
    fs::write(target.join(".cjin-holder"), "cjin 424242 in /elsewhere\n").unwrap();
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(2));
    let error = build_result(&b, &state, Some(&sha), Some(&store)).unwrap_err();
    let cjin_runner::ListingError::Fatal(message) = error else { panic!("{error:?}") };
    assert!(message.starts_with("4:"), "{message}");
    assert!(message.contains("tool fault: build-busy"), "{message}");
    assert!(message.contains("cjin 424242"), "{message}");
    assert!(message.contains(target.to_str().unwrap()), "{message}");
    let entries: BTreeSet<_> = fs::read_dir(&target).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(entries, [".cjin-holder".into(), ".cjin-lock".into()].into_iter().collect());
}

#[test]
fn distinct_states_keep_independent_worktree_builds() {
    if rerun_with_cargo("distinct_states_keep_independent_worktree_builds") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, b, first_state, sha) = fixture(dir.path());
    let second_state = dir.path().join("second-state");
    fs::create_dir_all(&second_state).unwrap();
    let first_store = Memory::default();
    let second_store = Memory::default();
    build(&a, &first_state, Some(&sha), Some(&first_store));
    let debug = work_folder(&first_state).join("debug");
    let before = rlib_mtimes(&debug);
    let before_deps = rlib_mtimes(&debug.join("deps"));
    assert!(!before.is_empty());
    assert!(!before_deps.is_empty());
    let (_, rows) = build(&b, &second_state, Some(&sha), Some(&second_store));
    assert_eq!(rlib_mtimes(&debug), before);
    assert_eq!(rlib_mtimes(&debug.join("deps")), before_deps);
    assert!(!rlib_mtimes(&work_folder(&second_state).join("debug/deps")).is_empty());
    assert!(rows.contains(&evaluator_row(&b, "two/src/lib.rs")), "{rows:?}");
    assert!(rows.iter().all(|row| !row.name.starts_with(a.to_str().unwrap())), "{rows:?}");
}

#[test]
fn build_cache_continues_an_existing_build_folder() {
    if rerun_with_cargo("build_cache_continues_an_existing_build_folder") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, c1) = fixture(dir.path());
    let store = Memory::default();
    let (notes, _) = build(&a, &state, Some(&c1), Some(&store));
    build_note(&notes, &format!("cargo: this build started from no Cargo build cache (base {c1})."));
    assert!(!a.join("target").exists());
    let target = work_folder(&state);
    let marker = target.join("marker");
    let one_mtime = fs::metadata(artifact(&target, "one")).unwrap().modified().unwrap();
    fs::write(&marker, "untouched").unwrap();
    let (notes, _) = build(&a, &state, Some(&c1), Some(&store));
    build_note(&notes, &format!("cargo: this build started from no Cargo build cache (base {c1})."));
    assert_eq!(fs::read_to_string(marker).unwrap(), "untouched");
    assert_eq!(fs::metadata(artifact(&target, "one")).unwrap().modified().unwrap(), one_mtime);
    assert!(!a.join("target").exists());

    fs::remove_dir_all(&target).unwrap();
    fs::create_dir(&target).unwrap();
    for name in [".cjin-lock", cjin_runner::FILLING, "stray"] {
        fs::write(target.join(name), "").unwrap();
    }
    let (notes, _) = build(&a, &state, Some(&c1), Some(&store));
    build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {c1} (base {c1})."));
    assert!(!target.join("stray").exists());
    assert!(!target.join(cjin_runner::FILLING).exists());
}

#[test]
fn listing_without_cache_configuration_never_writes_checkout_target() {
    if rerun_with_cargo("listing_without_cache_configuration_never_writes_checkout_target") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, _) = fixture(dir.path());
    build(&a, &state, None, None);
    assert!(!a.join("target").exists());

    let target = work_folder(&state);
    assert!(target.join(".cjin-lock").is_file());
    fs::write(target.join(cjin_runner::FILLING), []).unwrap();
    fs::write(target.join("stray"), []).unwrap();
    build(&a, &state, None, None);
    assert!(!target.join("stray").exists());
    assert!(!target.join(cjin_runner::FILLING).exists());
}

fn evaluator_row(top: &Path, name: &str) -> cjin_rows::Row {
    Evaluator::new(top).now(cjin_rows::WT, name)
}

fn tree(root: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, dir: &Path, files: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy();
            if [".cjin-lock", ".cjin-origin"].contains(&name.as_ref()) { continue; }
            if path.is_dir() { visit(root, &path, files); }
            else { files.insert(path.strip_prefix(root).unwrap().to_path_buf(), fs::read(&path).unwrap()); }
        }
    }
    let mut files = std::collections::BTreeMap::new();
    visit(root, root, &mut files);
    files
}

#[test]
fn build_cache_new_keeps_three_newest_commits() {
    if rerun_with_cargo("build_cache_new_keeps_three_newest_commits") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, c1) = fixture(dir.path());
    let store = Memory::default();
    build(&a, &state, Some(&c1), Some(&store));
    let mut expected = BTreeSet::new();
    for value in 2..=4 {
        fs::write(a.join("two/src/lib.rs"), format!("pub fn value() -> u32 {{ {value} }}\n#[test] fn works() {{ assert_eq!(value(), {value}); }}\n")).unwrap();
        git(&a, &["add", "two/src/lib.rs"]);
        git(&a, &["commit", "-qm", "change two"]);
        let sha = git(&a, &["rev-parse", "HEAD"]);
        build(&a, &state, Some(&sha), Some(&store));
        expected.insert(sha);
    }
    let cache = workspace_cache(&state);
    let entries: BTreeSet<_> = fs::read_dir(&cache).unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(entries, expected);
    assert!(!cache.join(c1).exists());
}

#[test]
fn build_cache_new_removes_unlocked_abandoned_copy() {
    if rerun_with_cargo("build_cache_new_removes_unlocked_abandoned_copy") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, c1) = fixture(dir.path());
    let store = Memory::default();
    build(&a, &state, Some(&c1), Some(&store));
    let abandoned = workspace_cache(&state).join(".tmp-999999-1");
    fs::create_dir(&abandoned).unwrap();
    fs::write(abandoned.join(".cjin-lock"), "").unwrap();
    fs::write(abandoned.join("junk"), "incomplete").unwrap();
    fs::write(a.join("two/src/lib.rs"), "pub fn value() -> u32 { 2 }\n#[test] fn works() { assert_eq!(value(), 2); }\n").unwrap();
    git(&a, &["add", "two/src/lib.rs"]);
    git(&a, &["commit", "-qm", "change two"]);
    let c2 = git(&a, &["rev-parse", "HEAD"]);
    build(&a, &state, Some(&c2), Some(&store));
    assert!(workspace_cache(&state).join(&c2).is_dir());
    assert!(!abandoned.exists());
}

#[test]
fn simultaneous_builds_place_one_whole_cache() {
    if rerun_with_cargo("simultaneous_builds_place_one_whole_cache") { return; }
    concurrent_builds(false);
}

#[test]
fn simultaneous_worktree_builds_place_one_whole_cache() {
    if rerun_with_cargo("simultaneous_worktree_builds_place_one_whole_cache") { return; }
    concurrent_builds(true);
}

fn concurrent_builds(other_worktree: bool) {
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let start = std::sync::Barrier::new(2);
    let (first, second) = std::thread::scope(|s| {
        let first = s.spawn(|| { start.wait(); build(&a, &state, Some(&sha), Some(&store)) });
        let second = s.spawn(|| { start.wait(); build(if other_worktree { &b } else { &a }, &state, Some(&sha), Some(&store)) });
        (first.join().unwrap(), second.join().unwrap())
    });
    for (notes, _) in [first, second] {
        let found: Vec<_> = notes.iter().filter(|s| s.starts_with("cargo: this build ")).collect();
        assert_eq!(found.len(), 1, "{notes:?}");
        assert!(found[0] == &format!("cargo: this build started from no Cargo build cache (base {sha}).")
            || found[0] == &format!("cargo: this build started from the Cargo build cache of commit {sha} (base {sha})."), "{notes:?}");
    }
    assert!(!a.join("target").exists());
    assert!(!b.join("target").exists());
    let target = work_folder(&state);
    let cache = workspace_cache(&state);
    let entries: Vec<_> = fs::read_dir(&cache).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(entries, [std::ffi::OsString::from(&sha)]);
    let cached = tree(&cache.join(&sha));
    assert!(!cached.is_empty());
    for name in ["debug/libone.rlib", "debug/libtwo.rlib"] {
        assert!(cached.contains_key(Path::new(name)), "{name}");
    }
    let built = tree(&target);
    assert!(cached.keys().all(|name| built.contains_key(name)));
    assert!(["debug/libone.rlib", "debug/libtwo.rlib"].iter()
        .all(|name| cached.get(Path::new(name)) == built.get(Path::new(name))));
    assert!(cache.join(&sha).join(".cjin-origin").is_file());
}
