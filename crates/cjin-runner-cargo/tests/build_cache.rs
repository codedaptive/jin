// codechi:test zit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::RowSource;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}, process::Command, time::{Duration, UNIX_EPOCH}};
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
    if std::env::var_os("CARGO").is_some_and(|cargo| cargo == env!("CARGO")) { return false; }
    let out = Command::new(std::env::current_exe().unwrap()).args(["--exact", test])
        .env("CARGO", env!("CARGO")).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("1 passed"), "{out:?}");
    true
}

fn build(top: &Path, state: &Path, sha: Option<&str>, store: Option<&Memory>) -> (Vec<String>, Vec<cjin_rows::Row>) {
    let (notes, rows, _) = inspect_build(top, state, sha, store, |_| ());
    (notes, rows)
}

fn inspect_build<T>(top: &Path, state: &Path, sha: Option<&str>, store: Option<&Memory>, inspect: impl FnOnce(&Path) -> T) -> (Vec<String>, Vec<cjin_rows::Row>, T) {
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into(), "two".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(top).set_up().unwrap();
    let tracked: BTreeSet<String> = ["one/src/lib.rs", "one/build.rs", "two/src/lib.rs", "one/Cargo.toml", "two/Cargo.toml", "Cargo.toml", ".cargo/config.toml"].into_iter().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let ctx = Execution { config: &config, evaluator: &evaluator, state, tracer: &tracer, tracked: &tracked, events: None, tools: None };
    let mut runner = Cargo::new(ctx);
    if let Some(store) = store { runner = runner.with_build_reads(store); }
    if let Some(sha) = sha { runner = runner.with_base(Some(sha.to_owned())); }
    tracer_fake::settle(top, None);
    runner.prebuild_cargo(&["one".into(), "two".into()]);
    let mut rows = runner.list(&config.runners[0], "one").unwrap().rows;
    rows.extend(runner.list(&config.runners[0], "two").unwrap().rows);
    let meta = runner.workspace_meta("one").unwrap();
    let target = Path::new(meta["target_directory"].as_str().unwrap());
    assert_eq!(target.parent().unwrap(), state.join("cargo-work"));
    assert_eq!(meta["target_directory"], runner.workspace_meta("two").unwrap()["target_directory"]);
    assert!(target.join(".cjin-lock").is_file());
    (runner.notes(), rows, inspect(target))
}

fn artifact(target: &Path, package: &str) -> PathBuf {
    let path = target.join(format!("debug/lib{package}.rlib"));
    assert!(path.is_file(), "{}", path.display());
    path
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
        let cached = workspace_cache(&state).join(&c1);
        let (notes, rows, _) = inspect_build(&b, &state, Some(&c2), Some(&store), |built| {
            assert_eq!(fs::metadata(artifact(built, "one")).unwrap().modified().unwrap(), fs::metadata(artifact(&cached, "one")).unwrap().modified().unwrap(), "{case}");
            assert_ne!(fs::read(artifact(built, "two")).unwrap(), fs::read(artifact(&cached, "two")).unwrap(), "{case}");
        });
        build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {c1} (base {c2})."));
        assert!(!b.join("target").exists(), "{case}");
        assert!(rows.contains(&evaluator_row(&b, "two/src/lib.rs")), "{case}: {rows:?}");
        assert!(rows.iter().all(|r| !r.name.starts_with(a.to_str().unwrap())), "{case}: {rows:?}");
    }
}

#[test]
fn build_cache_passes_over_and_keeps_gone_commit() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, c1) = fixture(dir.path());
    let store = Memory::default();
    build(&a, &state, Some(&c1), Some(&store));
    git(&b, &["commit", "--allow-empty", "-qm", "child"]);
    let c2 = git(&b, &["rev-parse", "HEAD"]);
    let gone = workspace_cache(&state).join("0000000000000000000000000000000000000000");
    fs::create_dir(&gone).unwrap();
    fs::write(gone.join(".cjin-origin"), "gone").unwrap();
    let (notes, _) = build(&b, &state, Some(&c2), Some(&store));
    build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {c1} (base {c2})."));
    assert!(gone.is_dir());
    assert!(workspace_cache(&state).join(c1).is_dir());
}

#[test]
fn build_cache_seeds_a_fresh_folder_for_the_same_checkout() {
    if rerun_with_cargo("build_cache_seeds_a_fresh_folder_for_the_same_checkout") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, c1) = fixture(dir.path());
    let store = Memory::default();
    let (notes, _, (first, mtime)) = inspect_build(&a, &state, Some(&c1), Some(&store), |target| {
        fs::write(target.join("marker"), "not cached").unwrap();
        (target.to_owned(), fs::metadata(artifact(target, "one")).unwrap().modified().unwrap())
    });
    build_note(&notes, &format!("cargo: this build started from no Cargo build cache (base {c1})."));
    assert!(!first.exists());
    let (notes, _, _) = inspect_build(&a, &state, Some(&c1), Some(&store), |target| {
        assert_ne!(target, first);
        assert!(!target.join("marker").exists());
        assert_eq!(fs::metadata(artifact(target, "one")).unwrap().modified().unwrap(), mtime);
    });
    build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {c1} (base {c1})."));
    assert!(!a.join("target").exists());
}

#[test]
fn listing_without_cache_configuration_never_writes_checkout_target() {
    if rerun_with_cargo("listing_without_cache_configuration_never_writes_checkout_target") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, _) = fixture(dir.path());
    let (_, _, target) = inspect_build(&a, &state, None, None, Path::to_owned);
    assert!(!a.join("target").exists());
    assert!(!target.exists());
    fs::create_dir(&target).unwrap();
    for name in [".cjin-lock", cjin_runner::FILLING, "stray"] {
        fs::write(target.join(name), []).unwrap();
    }
    build(&a, &state, None, None);
    assert!(!target.exists());
}

#[test]
fn build_sweeps_dead_runs_but_keeps_live_ones_after_checkout_removal() {
    if rerun_with_cargo("build_sweeps_dead_runs_but_keeps_live_ones_after_checkout_removal") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let (notes, _, folder) = inspect_build(&b, &state, Some(&sha), Some(&store), Path::to_owned);
    build_note(&notes, &format!("cargo: this build started from no Cargo build cache (base {sha})."));
    assert!(!b.join("target").exists());
    fs::create_dir(&folder).unwrap();
    let lock = cjin_runner::HeldLock::try_hold(fs::File::create_new(folder.join(".cjin-lock")).unwrap()).unwrap();
    git(&a, &["worktree", "remove", "--force", b.to_str().unwrap()]);
    let (notes, _) = build(&a, &state, Some(&sha), Some(&store));
    build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {sha} (base {sha})."));
    assert!(!a.join("target").exists());
    assert!(folder.is_dir());
    drop(lock);
    build(&a, &state, Some(&sha), Some(&store));
    assert!(!folder.exists());
    assert!(fs::read_dir(state.join("cargo-work")).unwrap().next().is_none());
}

fn evaluator_row(top: &Path, name: &str) -> cjin_rows::Row {
    Evaluator::new(top).set_up().unwrap().now(cjin_rows::WT, name)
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
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let start = std::sync::Barrier::new(2);
    let (first, second) = std::thread::scope(|s| {
        let first = s.spawn(|| { start.wait(); inspect_build(&a, &state, Some(&sha), Some(&store), |dir| (dir.to_owned(), tree(dir))) });
        let second = s.spawn(|| { start.wait(); inspect_build(&a, &state, Some(&sha), Some(&store), |dir| (dir.to_owned(), tree(dir))) });
        (first.join().unwrap(), second.join().unwrap())
    });
    let [(first, _, (a_dir, a_tree)), (second, _, (b_dir, b_tree))] = [first, second];
    for notes in [first, second] {
        let found: Vec<_> = notes.iter().filter(|s| s.starts_with("cargo: this build ")).collect();
        assert_eq!(found.len(), 1, "{notes:?}");
        assert!(found[0] == &format!("cargo: this build started from no Cargo build cache (base {sha}).")
            || found[0] == &format!("cargo: this build started from the Cargo build cache of commit {sha} (base {sha})."), "{notes:?}");
    }
    assert!(!a.join("target").exists());
    assert_ne!(a_dir, b_dir);
    assert!(!a_dir.exists() && !b_dir.exists());
    let cache = workspace_cache(&state);
    let entries: Vec<_> = fs::read_dir(&cache).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(entries, [std::ffi::OsString::from(&sha)]);
    let cached = tree(&cache.join(&sha));
    assert!(!cached.is_empty());
    for name in ["debug/libone.rlib", "debug/libtwo.rlib"] {
        assert!(cached.contains_key(Path::new(name)), "{name}");
    }
    assert!([a_tree, b_tree].iter().any(|built| {
        cached.keys().all(|name| built.contains_key(name))
            && ["debug/libone.rlib", "debug/libtwo.rlib"].iter()
                .all(|name| cached.get(Path::new(name)) == built.get(Path::new(name)))
    }));
    assert!(cache.join(&sha).join(".cjin-origin").is_file());
}
