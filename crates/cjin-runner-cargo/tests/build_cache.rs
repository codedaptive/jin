// codechi:test zit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig, TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::RowSource;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}, process::Command, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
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

#[path = "support/rerun_with_cargo.rs"]
mod rerun_with_cargo;
use rerun_with_cargo::rerun_with_cargo;

fn build(top: &Path, state: &Path, sha: Option<&str>, store: Option<&Memory>) -> (Vec<String>, Vec<cjin_rows::Row>) {
    build_before_finish(top, state, sha, store, |_| {})
}

fn build_before_finish(top: &Path, state: &Path, sha: Option<&str>, store: Option<&Memory>, before_finish: impl FnOnce(&Path)) -> (Vec<String>, Vec<cjin_rows::Row>) {
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into(), "two".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(top);
    let tracked: BTreeSet<String> = ["one/src/lib.rs", "one/build.rs", "two/src/lib.rs", "one/Cargo.toml", "two/Cargo.toml", "Cargo.toml", ".cargo/config.toml"].into_iter().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let ctx = Execution { config: &config, evaluator: &evaluator, state, tracer: &tracer, tracked: &tracked, events: None };
    let mut runner = Cargo::new(ctx);
    if let Some(store) = store { runner = runner.with_build_reads(store); }
    if let Some(sha) = sha { runner = runner.with_base(Some(sha.to_owned())); }
    runner.prebuild_cargo(&["one".into(), "two".into()], Instant::now() + Duration::from_secs(3600));
    let mut rows = runner.list(&crate::listing_call(&config.runners[0], "one")).unwrap().rows;
    rows.extend(runner.list(&crate::listing_call(&config.runners[0], "two")).unwrap().rows);
    let work = work_folders(state, top).into_iter().find(|path| path.join("debug/libone.rlib").is_file()).unwrap();
    before_finish(&work);
    runner.finish_builds();
    (runner.notes(), rows)
}

fn artifact(target: &Path, package: &str) -> PathBuf {
    let path = target.join(format!("debug/lib{package}.rlib"));
    assert!(path.is_file(), "{}", path.display());
    path
}

fn work_folders(state: &Path, top: &Path) -> Vec<PathBuf> {
    fs::read_dir(state.join("cargo-work")).unwrap().map(|e| e.unwrap().path())
        .filter(|path| fs::read_to_string(path.join(".cjin-folder"))
            .is_ok_and(|name| name.trim() == top.to_str().unwrap()))
        .collect()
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
fn cold_build_lists_and_runs_every_harness() {
    if rerun_with_cargo("cold_build_lists_and_runs_every_harness") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, _, state, _) = fixture(dir.path());
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['one','two','derive_local']\nresolver='2'\n").unwrap();
    fs::create_dir_all(top.join("derive_local/src")).unwrap();
    fs::write(top.join("derive_local/Cargo.toml"), "[package]\nname='derive_local'\nversion='0.1.0'\nedition='2021'\n[lib]\nproc-macro=true\n[features]\nextra=[]\n").unwrap();
    fs::write(top.join("derive_local/src/lib.rs"), "extern crate proc_macro;\nuse proc_macro::TokenStream;\n#[proc_macro_derive(Fixture)]\npub fn fixture(_: TokenStream) -> TokenStream { TokenStream::new() }\n").unwrap();
    for (name, features) in [("one", ""), ("two", ",features=['extra']")] {
        let manifest = top.join(name).join("Cargo.toml");
        let original = fs::read_to_string(&manifest).unwrap();
        fs::write(manifest, format!("{original}\n[dependencies]\nderive_local={{path='../derive_local'{features}}}\n")).unwrap();
        let lib = top.join(name).join("src/lib.rs");
        let original = fs::read_to_string(&lib).unwrap();
        fs::write(lib, format!("/// ```\n/// assert_eq!(1 + 1, 2);\n/// ```\npub fn documented() {{}}\n#[derive(derive_local::Fixture)]\nstruct Marker;\n{original}")).unwrap();
    }
    git(&top, &["add", "."]);
    git(&top, &["commit", "-qm", "add doctests and feature unification"]);
    let sha = git(&top, &["rev-parse", "HEAD"]);
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into(), "two".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let tracked: BTreeSet<String> = ["one/src/lib.rs", "one/build.rs", "two/src/lib.rs", "one/Cargo.toml", "two/Cargo.toml", "derive_local/Cargo.toml", "derive_local/src/lib.rs", "Cargo.toml", ".cargo/config.toml"].into_iter().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
    let store = Memory::default();
    let runner = Cargo::new(ctx).with_build_reads(&store).with_base(Some(sha.clone()));
    runner.prebuild_cargo(&["one".into(), "two".into()], Instant::now() + Duration::from_secs(3600));
    let ids: Vec<_> = ["one", "two"].into_iter().flat_map(|root| {
        runner.list(&crate::listing_call(&config.runners[0], root)).unwrap_or_else(|error| panic!("{root}: {error:?}; notes: {:?}", runner.notes())).tests
    }).collect();
    let cases: Vec<_> = ids.iter().map(|id| TestCase::parse(id, &config.runners[0]).unwrap()).collect();
    let harnesses: Vec<_> = cases.iter().filter(|case| matches!(&case.kind, TestKind::Cargo { kind, .. } if kind != "doc")).collect();
    let docs: Vec<_> = cases.iter().filter(|case| matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "doc")).collect();
    assert_eq!(harnesses.len(), 2, "{ids:?}");
    assert_eq!(docs.len(), 2, "{ids:?}");
    let runs: Vec<_> = harnesses.iter().map(|case| (case, runner.run(case))).collect();
    let notes = runner.notes();
    build_note(&notes, &format!("cargo: this build started from no Cargo build cache (base {sha})."));
    for (case, run) in runs {
        let run = run.unwrap_or_else(|error| panic!("{}: {error:?}; notes: {notes:?}", case.id));
        assert_eq!(run.outcome, "pass", "{}: {}; notes: {notes:?}", case.id, run.why);
    }
    assert!(notes.iter().all(|note| !note.contains("was gone")), "{notes:?}");
}

#[test]
fn unchanged_path_unit_is_reused_with_a_new_store() {
    if rerun_with_cargo("unchanged_path_unit_is_reused_with_a_new_store") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, _, state, sha) = fixture(dir.path());
    let first_store = Memory::default();
    build(&top, &state, Some(&sha), Some(&first_store));
    let second_store = Memory::default();
    build_before_finish(&top, &state, Some(&sha), Some(&second_store), |work| {
        assert_eq!(
            fs::metadata(artifact(work, "two")).unwrap().modified().unwrap(),
            fs::metadata(artifact(&workspace_cache(&state).join(&sha), "two")).unwrap().modified().unwrap(),
        );
    });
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
        let built = workspace_cache(&state).join(&c2);
        assert_eq!(fs::metadata(artifact(&built, "one")).unwrap().modified().unwrap(), fs::metadata(artifact(&cached, "one")).unwrap().modified().unwrap(), "{case}");
        assert_ne!(fs::read(artifact(&built, "two")).unwrap(), fs::read(artifact(&cached, "two")).unwrap(), "{case}");
        assert!(rows.contains(&evaluator_row(&b, "two/src/lib.rs")), "{case}: {rows:?}");
        assert!(rows.iter().all(|r| !r.name.starts_with(a.to_str().unwrap())), "{case}: {rows:?}");
    }
}

#[test]
fn finish_builds_moves_the_working_build_to_cache() {
    use std::{cell::Cell, os::unix::fs::MetadataExt};
    if rerun_with_cargo("finish_builds_moves_the_working_build_to_cache") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, _, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let inode = Cell::new(0);
    build_before_finish(&top, &state, Some(&sha), Some(&store), |work| {
        inode.set(fs::metadata(artifact(work, "one")).unwrap().ino());
    });
    let cache = workspace_cache(&state).join(&sha);
    assert!(cache.is_dir());
    assert_eq!(fs::metadata(artifact(&cache, "one")).unwrap().ino(), inode.get());
    assert!(work_folders(&state, &top).is_empty());
}

#[test]
fn finish_builds_preserves_held_work_and_sweeps_free_leftovers() {
    if rerun_with_cargo("finish_builds_preserves_held_work_and_sweeps_free_leftovers") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, _, state, sha) = fixture(dir.path());
    let work = state.join("cargo-work");
    let held = work.join("held");
    let leftover = work.join("leftover");
    for folder in [&held, &leftover] {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join(".cjin-folder"), top.to_str().unwrap()).unwrap();
        fs::write(folder.join(".cjin-lock"), []).unwrap();
    }
    let old_with_lock = work.join(".old-with-lock");
    let old_without_lock = work.join(".old-without-lock");
    fs::create_dir(&old_with_lock).unwrap();
    fs::write(old_with_lock.join(".cjin-lock"), []).unwrap();
    fs::create_dir(&old_without_lock).unwrap();
    let lock = fs::File::options().read(true).write(true).open(held.join(".cjin-lock")).unwrap();
    let _held = cjin_runner::HeldLock::try_hold(lock).unwrap();
    let store = Memory::default();
    build_before_finish(&top, &state, Some(&sha), Some(&store), |_| {});
    assert!(held.is_dir());
    assert!(!leftover.exists());
    for path in [&old_with_lock, &old_without_lock] {
        assert!(!path.exists(), "{}", path.display());
    }
}

#[test]
fn a_build_sweeps_what_a_killed_reserve_left_and_never_a_reserve_in_progress() {
    if rerun_with_cargo("a_build_sweeps_what_a_killed_reserve_left_and_never_a_reserve_in_progress") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, _, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let mut base = PathBuf::new();
    build_before_finish(&top, &state, Some(&sha), Some(&store), |work| base = work.to_path_buf());
    let work = state.join("cargo-work");
    let killed = work.join("killed");
    fs::create_dir_all(killed.join("debug")).unwrap();
    fs::write(killed.join("debug/junk"), []).unwrap();
    let killed_lock = work.join("killed.lock");
    let gone_lock = work.join("gone.lock");
    fs::write(&killed_lock, []).unwrap();
    fs::write(&gone_lock, []).unwrap();
    fs::create_dir(&base).unwrap();
    fs::write(base.join("sentinel"), []).unwrap();
    fs::write(base.join(".cjin-lock"), []).unwrap();
    let mut base_lock = base.clone();
    base_lock.as_mut_os_string().push(".lock");
    let file = fs::File::options().create(true).truncate(false).read(true).write(true).open(&base_lock).unwrap();
    let _held = cjin_runner::HeldLock::try_hold(file).unwrap();
    build(&top, &state, Some(&sha), Some(&store));
    for (path, expected) in [(&killed, false), (&killed_lock, false), (&gone_lock, false),
        (&base.join("sentinel"), true), (&base.join(".cjin-lock"), true), (&base_lock, true)] {
        assert_eq!(path.exists(), expected, "{}", path.display());
    }
    let locks: BTreeSet<_> = fs::read_dir(&work).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "lock")).collect();
    assert_eq!(locks, BTreeSet::from([base_lock]));
}

#[test]
fn a_hold_that_fails_after_reserving_discards_its_folder() {
    if rerun_with_cargo("a_hold_that_fails_after_reserving_discards_its_folder") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, _, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let mut base = PathBuf::new();
    build_before_finish(&top, &state, Some(&sha), Some(&store), |work| base = work.to_path_buf());
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(elsewhere.join(".cjin-folder")).unwrap();
    fs::write(elsewhere.join(".cjin-folder/keep"), []).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &base).unwrap();
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into(), "two".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let tracked: BTreeSet<String> = ["one/src/lib.rs", "one/build.rs", "two/src/lib.rs", "one/Cargo.toml", "two/Cargo.toml", "Cargo.toml", ".cargo/config.toml"].into_iter().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
    let runner = Cargo::new(ctx).with_build_reads(&store).with_base(Some(sha));
    runner.prebuild_cargo(&["one".into(), "two".into()], Instant::now() + Duration::from_secs(3600));
    assert!(fs::symlink_metadata(&base).is_err(), "{}", base.display());
    runner.finish_builds();
    assert!(elsewhere.join(".cjin-folder").is_dir());
}

#[test]
fn a_reserve_that_cannot_lock_its_folder_leaves_it_for_the_next_build() {
    use std::os::unix::fs::PermissionsExt;
    if rerun_with_cargo("a_reserve_that_cannot_lock_its_folder_leaves_it_for_the_next_build") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, _, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let mut base = PathBuf::new();
    build_before_finish(&top, &state, Some(&sha), Some(&store), |work| base = work.to_path_buf());
    fs::create_dir(&base).unwrap();
    fs::set_permissions(&base, fs::Permissions::from_mode(0o555)).unwrap();
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into(), "two".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let tracked: BTreeSet<String> = ["one/src/lib.rs", "one/build.rs", "two/src/lib.rs", "one/Cargo.toml", "two/Cargo.toml", "Cargo.toml", ".cargo/config.toml"].into_iter().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let mut listing = None;
    for attempt in 0..2 {
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
        let runner = Cargo::new(ctx).with_build_reads(&store).with_base(Some(sha.clone()));
        runner.prebuild_cargo(&["one".into(), "two".into()], Instant::now() + Duration::from_secs(3600));
        if attempt == 1 { listing = Some(runner.list(&crate::listing_call(&config.runners[0], "one"))); }
        runner.finish_builds();
    }
    let remains = base.exists();
    if remains { fs::set_permissions(&base, fs::Permissions::from_mode(0o755)).unwrap(); }
    assert!(!remains, "{}", base.display());
    let locks: Vec<_> = fs::read_dir(state.join("cargo-work")).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "lock")).collect();
    assert!(locks.is_empty(), "{locks:?}");
    assert!(listing.unwrap().is_ok());
}

#[test]
fn build_refills_an_interrupted_working_folder() {
    if rerun_with_cargo("build_refills_an_interrupted_working_folder") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, _, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let mut target = PathBuf::new();
    build_before_finish(&top, &state, Some(&sha), Some(&store), |work| target = work.to_path_buf());
    fs::create_dir(&target).unwrap();
    for name in [cjin_runner::FILLING, "stray"] {
        fs::write(target.join(name), []).unwrap();
    }
    let (notes, _) = build_before_finish(&top, &state, Some(&sha), Some(&store), |work| {
        assert!(!work.join("stray").exists());
        assert!(!work.join(cjin_runner::FILLING).exists());
        assert!(artifact(work, "one").is_file());
    });
    build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {sha} (base {sha})."));
    assert!(!target.exists());
}

#[test]
fn build_removes_the_working_folder_of_a_removed_checkout() {
    if rerun_with_cargo("build_removes_the_working_folder_of_a_removed_checkout") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, removed, state, sha) = fixture(dir.path());
    git(&top, &["worktree", "remove", "--force", removed.to_str().unwrap()]);
    let work = state.join("cargo-work");
    let held = work.join("gone-held");
    let free = work.join("gone-free");
    let absent = work.join("gone-absent");
    for path in [&held, &free, &absent] {
        fs::create_dir_all(path).unwrap();
        fs::write(path.join(".cjin-folder"), removed.to_str().unwrap()).unwrap();
    }
    for path in [&held, &free] { fs::write(path.join(".cjin-lock"), []).unwrap(); }
    let lock = fs::File::options().read(true).write(true).open(held.join(".cjin-lock")).unwrap();
    let lock = cjin_runner::HeldLock::try_hold(lock).unwrap();
    let store = Memory::default();
    build(&top, &state, Some(&sha), Some(&store));
    for (path, kept) in [(&held, true), (&free, false), (&absent, false)] {
        assert_eq!(path.exists(), kept, "{}", path.display());
    }
    drop(lock);
    build(&top, &state, Some(&sha), Some(&store));
    assert!(!held.exists());
}

#[test]
fn listing_without_cache_configuration_never_writes_checkout_target() {
    if rerun_with_cargo("listing_without_cache_configuration_never_writes_checkout_target") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, _, state, _) = fixture(dir.path());
    build(&top, &state, None, None);
    assert!(!top.join("target").exists());
    assert!(work_folders(&state, &top).is_empty());
}

fn evaluator_row(top: &Path, name: &str) -> cjin_rows::Row {
    Evaluator::new(top).now(cjin_rows::WT, name)
}

fn tree(root: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, dir: &Path, files: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy();
            if [".cjin-lock", ".cjin-holder", ".cjin-origin"].contains(&name.as_ref()) { continue; }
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
fn two_folders_on_one_base_clone_the_same_cache_and_neither_changes_it() {
    if rerun_with_cargo("two_folders_on_one_base_clone_the_same_cache_and_neither_changes_it") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, c1) = fixture(dir.path());
    let store = Memory::default();
    let (notes, _) = build(&a, &state, Some(&c1), Some(&store));
    build_note(&notes, &format!("cargo: this build started from no Cargo build cache (base {c1})."));
    let cache = workspace_cache(&state);
    let first = cache.join(&c1);
    let held = |cache: &Path| (tree(cache), fs::read(cache.join(".cjin-origin")).unwrap());
    let snapshot = held(&first);
    let times: Vec<_> = ["one", "two"].into_iter().map(|name| fs::metadata(artifact(&first, name)).unwrap().modified().unwrap()).collect();
    let c = a.parent().unwrap().join("c");
    git(&a, &["worktree", "add", "--detach", c.to_str().unwrap(), &c1]);
    for (folder, value) in [(&b, 5), (&c, 6)] {
        fs::write(folder.join("two/src/lib.rs"), format!("pub fn value() -> u32 {{ {value} }}\n#[test] fn works() {{ assert_eq!(value(), {value}); }}\n")).unwrap();
        let (notes, _) = build(folder, &state, Some(&c1), Some(&store));
        build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {c1} (base {c1})."));
        assert!(held(&first) == snapshot, "{c1}: the cache changed");
        for (name, time) in ["one", "two"].into_iter().zip(&times) {
            assert_eq!(&fs::metadata(artifact(&first, name)).unwrap().modified().unwrap(), time);
        }
    }
    let entries: BTreeSet<_> = fs::read_dir(&cache).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(entries, BTreeSet::from([c1.clone()]));
    fs::write(a.join("two/src/lib.rs"), "pub fn value() -> u32 { 7 }\n#[test] fn works() { assert_eq!(value(), 7); }\n").unwrap();
    git(&a, &["add", "two/src/lib.rs"]);
    git(&a, &["commit", "-qm", "change two"]);
    let c2 = git(&a, &["rev-parse", "HEAD"]);
    let d = a.parent().unwrap().join("d");
    git(&a, &["worktree", "add", "--detach", d.to_str().unwrap(), &c2]);
    let (notes, _) = build(&d, &state, Some(&c2), Some(&store));
    build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {c1} (base {c2})."));
    let entries: BTreeSet<_> = fs::read_dir(&cache).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(entries, BTreeSet::from([c1.clone(), c2.clone()]));
    assert!(held(&first) == snapshot, "{c1}: the cache changed");
    assert!(fs::read(artifact(&cache.join(c2), "two")).unwrap() != fs::read(artifact(&first, "two")).unwrap());
}

fn differing_path_sources(a: &Path, b: &Path) {
    for folder in [a, b] {
        let manifest = folder.join("one/Cargo.toml");
        let original = fs::read_to_string(&manifest).unwrap();
        fs::write(manifest, format!("{original}\n[dependencies]\ntwo={{path='../two'}}\n")).unwrap();
    }
    let source = b.join("two/src/lib.rs");
    let original = fs::read_to_string(&source).unwrap();
    fs::write(&source, format!("{original}pub fn extra() {{}}\n")).unwrap();
    fs::File::open(source).unwrap().set_modified(SystemTime::now() - Duration::from_secs(3600)).unwrap();
}

#[test]
fn a_cloned_cache_never_stands_in_for_this_folders_path_crate() {
    if rerun_with_cargo("a_cloned_cache_never_stands_in_for_this_folders_path_crate") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, c1) = fixture(dir.path());
    let store = Memory::default();
    differing_path_sources(&a, &b);
    build(&b, &state, None, Some(&store));
    build(&a, &state, Some(&c1), Some(&store));
    let source = b.join("one/src/lib.rs");
    let original = fs::read_to_string(&source).unwrap();
    fs::write(source, format!("{original}#[test] fn calls_extra() {{ two::extra(); }}\n")).unwrap();
    build_before_finish(&b, &state, Some(&c1), Some(&store), |work| {
        assert_ne!(fs::read(artifact(work, "two")).unwrap(), fs::read(artifact(&workspace_cache(&state).join(&c1), "two")).unwrap());
    });
}

#[test]
fn a_failed_build_from_a_kept_clone_cleans_it_and_retries_once() {
    if rerun_with_cargo("a_failed_build_from_a_kept_clone_cleans_it_and_retries_once") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, c1) = fixture(dir.path());
    let store = Memory::default();
    differing_path_sources(&a, &b);
    build(&b, &state, None, Some(&store));
    build(&a, &state, Some(&c1), Some(&store));
    let source = b.join("one/src/lib.rs");
    let original = fs::read_to_string(&source).unwrap();
    fs::write(source, format!("{original}#[test] fn calls_extra() {{ two::extra(); }}\n")).unwrap();

    let cache = workspace_cache(&state).join(&c1);
    let origin = cache.join(".cjin-origin");
    let mut lines: Vec<_> = fs::read_to_string(&origin).unwrap().lines().map(String::from).collect();
    let mut sources: serde_json::Value = serde_json::from_str(&lines[3]).unwrap();
    let row = sources["two@0.1.0"].as_array_mut().unwrap().iter_mut().find(|r| r[1] == "two/src/lib.rs").unwrap();
    row[2] = Evaluator::new(&b).now(cjin_rows::WT, "two/src/lib.rs").hash.into();
    lines[3] = sources.to_string();
    fs::write(origin, format!("{}\n", lines.join("\n"))).unwrap();
    build_before_finish(&b, &state, Some(&c1), Some(&store), |work| {
        assert_ne!(fs::read(artifact(work, "two")).unwrap(), fs::read(artifact(&cache, "two")).unwrap());
    });
}

#[test]
fn a_cloned_cache_never_passes_for_this_folders_path_crate() {
    if rerun_with_cargo("a_cloned_cache_never_passes_for_this_folders_path_crate") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, c1) = fixture(dir.path());
    let store = Memory::default();
    differing_path_sources(&a, &b);
    build(&b, &state, None, Some(&store));
    build(&a, &state, Some(&c1), Some(&store));
    build_before_finish(&b, &state, Some(&c1), Some(&store), |work| {
        assert_ne!(fs::read(artifact(work, "two")).unwrap(), fs::read(artifact(&workspace_cache(&state).join(&c1), "two")).unwrap());
    });
}

#[test]
fn a_cache_without_a_record_rebuilds_its_path_crates() {
    if rerun_with_cargo("a_cache_without_a_record_rebuilds_its_path_crates") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, c1) = fixture(dir.path());
    let store = Memory::default();
    build(&a, &state, Some(&c1), Some(&store));
    let cache = workspace_cache(&state).join(&c1);
    let origin = cache.join(".cjin-origin");
    let contents = fs::read_to_string(&origin).unwrap();
    fs::write(origin, format!("{}\n", contents.lines().take(3).collect::<Vec<_>>().join("\n"))).unwrap();
    let (notes, _) = build_before_finish(&b, &state, Some(&c1), Some(&store), |work| {
        assert_ne!(fs::metadata(artifact(work, "two")).unwrap().modified().unwrap(), fs::metadata(artifact(&cache, "two")).unwrap().modified().unwrap());
    });
    build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {c1} (base {c1})."));
}

#[test]
fn a_cache_without_a_record_is_replaced_after_one_clean_run() {
    if rerun_with_cargo("a_cache_without_a_record_is_replaced_after_one_clean_run") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, b, state, c1) = fixture(dir.path());
    let store = Memory::default();
    build(&a, &state, Some(&c1), Some(&store));
    let cache = workspace_cache(&state);
    let origin = cache.join(&c1).join(".cjin-origin");
    let contents = fs::read_to_string(&origin).unwrap();
    fs::write(&origin, format!("{}\n", contents.lines().take(3).collect::<Vec<_>>().join("\n"))).unwrap();
    build(&b, &state, Some(&c1), Some(&store));
    let contents = fs::read_to_string(&origin).unwrap();
    let lines: Vec<_> = contents.lines().collect();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[1], b.canonicalize().unwrap().to_str().unwrap());
    let entries: BTreeSet<_> = fs::read_dir(&cache).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(entries, BTreeSet::from([c1]));
}

#[test]
fn a_kept_harness_never_runs_a_program_of_a_removed_working_build() {
    if rerun_with_cargo("a_kept_harness_never_runs_a_program_of_a_removed_working_build") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, _) = fixture(dir.path());
    fs::write(a.join("Cargo.toml"), "[workspace]\nmembers=['one','two','kit']\nresolver='2'\n").unwrap();
    fs::create_dir_all(a.join("kit/src")).unwrap();
    fs::create_dir_all(a.join("kit/tests")).unwrap();
    fs::write(a.join("kit/Cargo.toml"), "[package]\nname='kit'\nversion='0.1.0'\nedition='2021'\n\n[[bin]]\nname='x'\npath='src/main.rs'\n").unwrap();
    fs::write(a.join("kit/src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(a.join("kit/tests/calls.rs"), "#[test] fn runs() { let status = std::process::Command::new(env!(\"CARGO_BIN_EXE_x\")).status().unwrap(); assert!(status.success()); }\n").unwrap();
    git(&a, &["add", "."]);
    git(&a, &["commit", "-qm", "add binary and integration test"]);
    let sha = git(&a, &["rev-parse", "HEAD"]);
    let c = a.parent().unwrap().join("c");
    git(&a, &["worktree", "add", "--detach", c.to_str().unwrap(), &sha]);
    let store = Memory::default();
    let run = |top: &Path| {
        let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["kit".into()], program: None }], ..Default::default() };
        let evaluator = Evaluator::new(top);
        let tracked: BTreeSet<String> = ["Cargo.toml", ".cargo/config.toml", "kit/Cargo.toml", "kit/src/main.rs", "kit/tests/calls.rs", "one/Cargo.toml", "one/src/lib.rs", "one/build.rs", "two/Cargo.toml", "two/src/lib.rs"].into_iter().map(str::to_owned).collect();
        let tracer = cjin_tracer_procio::Procio;
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
        let runner = Cargo::new(ctx).with_build_reads(&store).with_base(Some(sha.clone()));
        runner.prebuild_cargo(&["kit".into()], Instant::now() + Duration::from_secs(3600));
        let case = TestCase::parse("r:kit/test/calls::runs", &config.runners[0]).unwrap();
        let mut result = runner.run(&case);
        if matches!(result, Err(cjin_runner::RunError::Learned(_))) { result = runner.run(&case); }
        runner.finish_builds();
        (result, runner.notes())
    };
    let (first, notes) = run(&a);
    let first = first.unwrap_or_else(|error| panic!("{error:?}; notes: {notes:?}"));
    assert_eq!(first.outcome, "pass", "{}; notes: {notes:?}", first.why);
    assert!(work_folders(&state, &a).is_empty());
    let (second, notes) = run(&c);
    let second = second.unwrap_or_else(|error| panic!("{error:?}; notes: {notes:?}"));
    assert_eq!(second.outcome, "pass", "{}; notes: {notes:?}", second.why);
    build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {sha} (base {sha})."));
}

#[test]
fn a_kept_harness_never_reads_another_folders_manifest_dir() {
    if rerun_with_cargo("a_kept_harness_never_reads_another_folders_manifest_dir") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, _) = fixture(dir.path());
    fs::write(a.join("Cargo.toml"), "[workspace]\nmembers=['one','two','kit']\nresolver='2'\n").unwrap();
    fs::create_dir_all(a.join("kit/src")).unwrap();
    fs::create_dir_all(a.join("kit/tests")).unwrap();
    fs::write(a.join("kit/Cargo.toml"), "[package]\nname='kit'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    fs::write(a.join("kit/src/lib.rs"), "pub fn v() {}\n").unwrap();
    fs::write(a.join("kit/tests/reads.rs"), "#[test] fn reads() { assert_eq!(std::fs::read_to_string(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/data.txt\")).unwrap(), \"here\"); }\n").unwrap();
    git(&a, &["add", "."]);
    git(&a, &["commit", "-qm", "add manifest directory test"]);
    let sha = git(&a, &["rev-parse", "HEAD"]);
    let c = a.parent().unwrap().join("c");
    git(&a, &["worktree", "add", "--detach", c.to_str().unwrap(), &sha]);
    fs::write(a.join("kit/data.txt"), "there").unwrap();
    fs::write(c.join("kit/data.txt"), "here").unwrap();
    let store = Memory::default();
    let run = |top: &Path| {
        let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["kit".into()], program: None }], ..Default::default() };
        let evaluator = Evaluator::new(top);
        let tracked: BTreeSet<String> = ["Cargo.toml", ".cargo/config.toml", "kit/Cargo.toml", "kit/src/lib.rs", "kit/tests/reads.rs", "kit/data.txt", "one/Cargo.toml", "one/src/lib.rs", "one/build.rs", "two/Cargo.toml", "two/src/lib.rs"].into_iter().map(str::to_owned).collect();
        let tracer = cjin_tracer_procio::Procio;
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
        let runner = Cargo::new(ctx).with_build_reads(&store).with_base(Some(sha.clone()));
        runner.prebuild_cargo(&["kit".into()], Instant::now() + Duration::from_secs(3600));
        let case = TestCase::parse("r:kit/test/reads::reads", &config.runners[0]).unwrap();
        let mut result = runner.run(&case);
        if matches!(result, Err(cjin_runner::RunError::Learned(_))) { result = runner.run(&case); }
        runner.finish_builds();
        (result, runner.notes())
    };
    let _ = run(&a);
    let (second, notes) = run(&c);
    build_note(&notes, &format!("cargo: this build started from the Cargo build cache of commit {sha} (base {sha})."));
    let second = second.unwrap_or_else(|error| panic!("{error:?}; notes: {notes:?}"));
    assert_eq!(second.outcome, "pass", "{}; notes: {notes:?}", second.why);
}

#[test]
fn simultaneous_builds_place_one_whole_cache() {
    if rerun_with_cargo("simultaneous_builds_place_one_whole_cache") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (a, _, state, sha) = fixture(dir.path());
    let store = Memory::default();
    let start = std::sync::Barrier::new(2);
    let (first, second) = std::thread::scope(|s| {
        let first = s.spawn(|| { start.wait(); build(&a, &state, Some(&sha), Some(&store)) });
        let second = s.spawn(|| { start.wait(); build(&a, &state, Some(&sha), Some(&store)) });
        (first.join().unwrap(), second.join().unwrap())
    });
    for (notes, _) in [first, second] {
        let found: Vec<_> = notes.iter().filter(|s| s.starts_with("cargo: this build ")).collect();
        assert_eq!(found.len(), 1, "{notes:?}");
        assert!(found[0] == &format!("cargo: this build started from no Cargo build cache (base {sha}).")
            || found[0] == &format!("cargo: this build started from the Cargo build cache of commit {sha} (base {sha})."), "{notes:?}");
    }
    assert!(!a.join("target").exists());
    assert!(work_folders(&state, &a).is_empty());
    let cache = workspace_cache(&state);
    let entries: Vec<_> = fs::read_dir(&cache).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(entries, [std::ffi::OsString::from(&sha)]);
    let cached = tree(&cache.join(&sha));
    assert!(!cached.is_empty());
    for name in ["debug/libone.rlib", "debug/libtwo.rlib"] {
        assert!(cached.contains_key(Path::new(name)), "{name}");
    }
    assert!(cache.join(&sha).join(".cjin-origin").is_file());
}

#[test]
fn removed_cargo_targets_are_dropped() {
    if rerun_with_cargo("removed_cargo_targets_are_dropped") { return; }
    let mut failures = Vec::new();
    for together in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let (top, _, state, _) = fixture(dir.path());
        fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['one','two','kit']\nresolver='2'\n").unwrap();
        fs::create_dir_all(top.join("kit/src")).unwrap();
        fs::create_dir_all(top.join("kit/tests")).unwrap();
        fs::write(top.join("kit/Cargo.toml"), "[package]\nname='kit'\nversion='0.1.0'\nedition='2021'\n\n[[test]]\nname='skip'\npath='tests/skip.rs'\ntest=false\n").unwrap();
        fs::write(top.join("kit/src/lib.rs"), "pub fn value() -> u32 { 1 }\n").unwrap();
        fs::write(top.join("kit/tests/plain.rs"), "#[test] fn t() { assert_eq!(kit::value(), 1); }\n").unwrap();
        fs::write(top.join("kit/tests/old.rs"), "#[test] fn t() { assert_eq!(kit::value(), 1); }\n").unwrap();
        fs::write(top.join("kit/tests/skip.rs"), "#[test] fn t() { assert_eq!(kit::value(), 1); }\n").unwrap();
        let config = JinConfig {
            runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["kit".into(), "two".into()], program: None }],
            ..Default::default()
        };
        let evaluator = Evaluator::new(&top);
        let tracked: BTreeSet<String> = ["Cargo.toml", ".cargo/config.toml", "kit/Cargo.toml", "kit/src/lib.rs",
            "kit/tests/old.rs", "kit/tests/plain.rs", "kit/tests/skip.rs", "two/Cargo.toml", "two/src/lib.rs"].into_iter().map(str::to_owned).collect();
        let tracer = cjin_tracer_procio::Procio;
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
        let runner_config = &config.runners[0];
        let original = Cargo::new(ctx).listing_only();
        if together { original.prebuild_cargo(&["kit".into(), "two".into()], Instant::now() + Duration::from_secs(3600)); }
        let listed = original.list(&crate::listing_call(runner_config, "kit")).unwrap();
        assert!(listed.tests.iter().any(|id| id == "r:kit/test/old::t"), "together={together}: {:?}", listed.tests);
        drop(original);
        fs::remove_file(top.join("kit/tests/old.rs")).unwrap();
        let runner = Cargo::new(ctx);
        if together { runner.prebuild_cargo(&["kit".into(), "two".into()], Instant::now() + Duration::from_secs(3600)); }
        let plain = cjin_cases::TestCase::parse("r:kit/test/plain::t", runner_config).unwrap();
        let result = runner.run(&plain).unwrap();
        assert_eq!(result.outcome, "pass", "together={together}: {result:?}");
        for id in ["r:kit/test/old::t", "r:kit/unit/nolib::t", "r:kit/test/skip::t"] {
            let case = cjin_cases::TestCase::parse(id, runner_config).unwrap();
            let result = runner.run(&case);
            if !matches!(&result, Err(cjin_runner::RunError::Gone { message }) if message.contains(id)) {
                failures.push(format!("together={together}, {id}: {result:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "expected dropped tests: {failures:#?}");
}

#[test]
fn listed_target_without_its_harness_file_is_a_tool_fault() {
    if rerun_with_cargo("listed_target_without_its_harness_file_is_a_tool_fault") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, _, state, _) = fixture(dir.path());
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['one','two','kit']\nresolver='2'\n").unwrap();
    fs::create_dir_all(top.join("kit/src")).unwrap();
    fs::create_dir_all(top.join("kit/tests")).unwrap();
    fs::write(top.join("kit/Cargo.toml"), "[package]\nname='kit'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    fs::write(top.join("kit/src/lib.rs"), "pub fn value() -> u32 { 1 }\n").unwrap();
    fs::write(top.join("kit/tests/plain.rs"), "#[test] fn t() { assert_eq!(kit::value(), 1); }\n").unwrap();
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["kit".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let tracked: BTreeSet<String> = ["Cargo.toml", ".cargo/config.toml", "kit/Cargo.toml", "kit/src/lib.rs", "kit/tests/plain.rs"]
        .into_iter().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
    let runner = Cargo::new(ctx).listing_only();
    let config = &config.runners[0];
    let id = "r:kit/test/plain::t";
    let listed = runner.list(&crate::listing_call(config, "kit")).unwrap();
    assert!(listed.tests.iter().any(|found| found == id), "{:?}", listed.tests);
    let folders = work_folders(&state, &top);
    assert_eq!(folders.len(), 1);
    let binaries: Vec<_> = fs::read_dir(folders[0].join("debug/deps")).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("plain-"))
            && path.extension().is_none() && path.is_file()).collect();
    assert_eq!(binaries.len(), 1, "{binaries:?}");
    fs::remove_file(&binaries[0]).unwrap();
    let case = cjin_cases::TestCase::parse(id, config).unwrap();
    let result = runner.run(&case);
    let Err(cjin_runner::RunError::Pending { message, fault: Some(fault), tracer_fault: false, .. }) = result else {
        panic!("expected build-output-missing, got {result:?}");
    };
    assert!(message.contains(binaries[0].to_str().unwrap()), "{message}");
    assert_eq!(cjin_cases::ToolFault::from_text(&fault), Some(cjin_cases::ToolFault::new(
        "build-output-missing", "the same command, which builds it again")));
}

fn listing_call<'a>(runner: &'a cjin_cases::RunnerConfig, root: &'a str) -> cjin_runner::ListingCall<'a> {
    cjin_runner::ListingCall {
        runner,
        root,
        end: std::time::Instant::now() + std::time::Duration::from_secs(3600),
    }
}
