#![cfg(unix)]
#[path = "python/fixture.rs"]
mod fixture;
#[path = "../../cjin-execution/tests/support/legacy_watcher.rs"]
mod legacy_watcher;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_cargo::Cargo;
use cjin_store::{BuildReads, ReadOnlyRefusal};
use std::{collections::BTreeSet, env, fs, path::Path, sync::Mutex};
use store_memory::Memory;

#[test]
fn listing_rejects_a_source_rewritten_during_build() {
    if env::var_os("JIN_CHANGED_CARGO_FIXTURE").is_none() {
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        let path = env::var_os("PATH").unwrap();
        let home = tempfile::tempdir().unwrap();
        let output = std::process::Command::new(env::current_exe().unwrap())
            .args(["--exact", "listing_rejects_a_source_rewritten_during_build"])
            .env("JIN_CHANGED_CARGO_FIXTURE", "1")
            .env("PATH", env::join_paths([bin.to_path_buf()].into_iter().chain(env::split_paths(&path))).unwrap())
            .env("CARGO", env!("CARGO")).env("CARGO_NET_OFFLINE", "true")
            .env_remove("CARGO_TARGET_DIR").env("CARGO_HOME", home.path())
            .output().unwrap();
        assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        return;
    }
    let mut failed = Vec::new();
    for (rewrite, fail) in [(false, false), (true, false), (true, true)] {
        let row = std::panic::catch_unwind(|| {
            fixture::fixture("cargo", &[], |ctx| {
                let top = ctx.evaluator.top();
                let bin = Path::new(env!("CARGO")).parent().unwrap();
                fs::create_dir_all(top.join(".cargo")).unwrap();
                fs::write(top.join(".cargo/config.toml"), format!(
                    "[net]\noffline = true\n[build]\nrustc = '{0}/rustc'\nrustdoc = '{0}/rustdoc'\ntarget-dir = '{1}/target'\njobs = 1\n[profile.test]\ndebug = 0\nincremental = false\ncodegen-units = 1\n", bin.display(), top.display()
                )).unwrap();
                fs::create_dir_all(top.join("sample/src")).unwrap();
                let targets = if fail { "\n[[test]]\nname='a_first'\npath='tests/a_first.rs'\n\n[[test]]\nname='z_fail'\npath='tests/z_fail.rs'\nharness=false\n" } else { "" };
                fs::write(top.join("sample/Cargo.toml"), format!("[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n{targets}")).unwrap();
                fs::write(top.join("sample/src/lib.rs"), "#[test] fn sample() {}\n").unwrap();
                if fail {
                    fs::create_dir_all(top.join("sample/tests")).unwrap();
                    fs::write(top.join("sample/tests/a_first.rs"), "#[test] fn first() {}\n").unwrap();
                    fs::write(top.join("sample/tests/z_fail.rs"), "fn main() { std::process::exit(1); }\n").unwrap();
                }
                let build = if rewrite && !fail {
                    "fn main() { let p = \"src/lib.rs\"; let b = std::fs::read(p).unwrap(); std::fs::write(p, b).unwrap(); }\n"
                } else { "fn main() {}\n" };
                fs::write(top.join("sample/build.rs"), build).unwrap();
                let output = std::process::Command::new(env!("CARGO")).current_dir(top)
                    .args(["generate-lockfile", "--offline", "--manifest-path", "sample/Cargo.toml"]).output().unwrap();
                assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
                let tracked = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/build.rs", "sample/src/lib.rs",
                    "sample/tests/a_first.rs", "sample/tests/z_fail.rs"]
                    .into_iter().map(String::from).collect();
                tracer_fake::settle(top, Some(ctx.state));
                let events = |_| {
                    let path = top.join("sample/src/lib.rs");
                    fs::write(&path, fs::read(&path).unwrap()).unwrap();
                    cjin_rows::WatchedChanges { written: ["sample/src/lib.rs".to_string()].into(), ..Default::default() }
                };
                let watcher = legacy_watcher::LegacyWatcher(&events);
                let ctx = Execution { tracked: &tracked, events: if fail { Some(&watcher) } else { None }, ..ctx };
                let store = Memory::default();
                let result = Cargo::new(ctx).listing_only().with_build_reads(&store).list(&ctx.config.runners[0], "sample");
                let stored = store.build_reads("built-from:sample", "unit/sample").unwrap();
                if fail {
                    assert!(matches!(&result, Err(ListingError::Pending { unkept: Some(cjin_runner::Unkept::Changed(file)), stop: None, tests, .. })
                        if file == "sample/src/lib.rs" && tests.iter().any(|id| id == "r:sample/test/a_first::first")),
                        "expected changed listing after first target listed: {:?}", result.as_ref().err());
                    assert!(stored.is_none(), "failed listing stored unit built-from rows: {stored:?}");
                    let first = store.build_reads("built-from:sample", "test/a_first").unwrap();
                    assert!(first.is_none(), "failed listing stored first target built-from rows: {first:?}");
                } else if rewrite {
                    assert!(matches!(&result, Err(ListingError::Pending { unkept: Some(cjin_runner::Unkept::Changed(file)), stop: None, .. }) if file == "sample/src/lib.rs"),
                        "expected changed source, not a fatal error: {:?}", result.as_ref().err());
                    assert!(stored.is_none(), "changed listing stored built-from rows: {stored:?}");
                } else {
                    assert!(result.is_ok(), "expected unchanged listing: {:?}", result.err());
                    assert!(stored.is_some_and(|rows| rows.iter().any(|row| row.kind == cjin_rows::WT && row.name == "sample/src/lib.rs")), "unchanged listing did not store the source");
                }
            });
        });
        if row.is_err() { failed.push((rewrite, fail)); }
    }
    assert!(failed.is_empty(), "failed rewrite rows: {failed:?}");
}

#[derive(Default)]
struct ObservedStore {
    memory: Memory,
    looked_up: Mutex<Vec<(String, String)>>,
    refuse: bool,
    first_only: bool,
    writes: std::sync::atomic::AtomicUsize,
}

impl BuildReads for ObservedStore {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        self.memory.programs(test)
    }

    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.memory.learn_program(test, program)
    }

    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<cjin_rows::Row>>, String> {
        self.looked_up.lock().unwrap().push((unit.into(), artifact.into()));
        self.memory.build_reads(unit, artifact)
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[cjin_rows::Row]) -> Result<(), String> {
        if self.refuse && (!self.first_only || self.writes.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0) {
            return Err(ReadOnlyRefusal::new("save_build_reads").to_string());
        }
        self.memory.save_build_reads(unit, artifact, rows)
    }

    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        self.memory.build_writes(unit)
    }

    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.memory.save_build_writes(unit, files)
    }
}

#[test]
fn listing_judges_changes_before_keeping_unit_reads_or_returning_refusal() {
    if env::var_os("JIN_LISTING_KEEP_CASE").is_none() {
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        let path = env::var_os("PATH").unwrap();
        let home = tempfile::tempdir().unwrap();
        let mut reports = Vec::new();
        let mut failed = false;
        for case in ["unchanged", "changed", "listing-fault", "listing-fault-untracked", "refused-unchanged", "refused-first-root", "batch-kept", "batch-second-changed"] {
            let output = std::process::Command::new(env::current_exe().unwrap())
                .args(["--exact", "listing_judges_changes_before_keeping_unit_reads_or_returning_refusal"])
                .env("JIN_LISTING_KEEP_CASE", case)
                .env("PATH", env::join_paths([bin.to_path_buf()].into_iter().chain(env::split_paths(&path))).unwrap())
                .env("CARGO", env!("CARGO")).env("CARGO_NET_OFFLINE", "true")
                .env_remove("CARGO_TARGET_DIR").env("CARGO_HOME", home.path())
                .output().unwrap();
            if output.status.success() {
                reports.push(format!("{case}: passed"));
            } else {
                failed = true;
                reports.push(format!("{case}: {}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)));
            }
        }
        assert!(!failed, "{}", reports.join("\n"));
        return;
    }
    let case = env::var("JIN_LISTING_KEEP_CASE").unwrap();
    let changed = case == "changed";
    let refused = case.starts_with("refused-");
    let batch = case.starts_with("batch-");
    let untracked_fault = case == "listing-fault-untracked";
    let listing_fault = case == "listing-fault" || untracked_fault;
    fixture::fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        fs::create_dir_all(top.join(".cargo")).unwrap();
        fs::write(top.join(".cargo/config.toml"), format!(
            "[net]\noffline = true\n[build]\nrustc = '{0}/rustc'\nrustdoc = '{0}/rustdoc'\ntarget-dir = '{1}/target'\njobs = 1\n[profile.test]\ndebug = 0\nincremental = false\ncodegen-units = 1\n", bin.display(), top.display()
        )).unwrap();
        fs::create_dir_all(top.join("sample/src")).unwrap();
        let targets = if listing_fault { "\n[[test]]\nname='a_first'\npath='tests/a_first.rs'\n\n[[test]]\nname='z_fail'\npath='tests/z_fail.rs'\n" } else { "" };
        let harness = if listing_fault && !untracked_fault { "harness=false\n" } else { "" };
        fs::write(top.join("sample/Cargo.toml"), format!("[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n{targets}{harness}")).unwrap();
        fs::write(top.join("sample/src/lib.rs"), "#[test] fn sample() {}\n").unwrap();
        if listing_fault {
            fs::create_dir_all(top.join("sample/tests")).unwrap();
            fs::write(top.join("sample/tests/a_first.rs"), "#[test] fn first() {}\n").unwrap();
            let source = if untracked_fault {
                fs::write(top.join("sample/local"), "x").unwrap();
                r#"#[used]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
#[cfg_attr(not(target_os = "macos"), link_section = ".init_array")]
static FAIL: extern "C" fn() = { extern "C" fn fail() { let _ = include_str!("../local"); std::process::exit(1); } fail };
#[test] fn t() {}
"#
            } else { "fn main() { std::process::exit(1); }\n" };
            fs::write(top.join("sample/tests/z_fail.rs"), source).unwrap();
        }
        if batch {
            fs::create_dir_all(top.join("other/src")).unwrap();
            fs::write(top.join("other/Cargo.toml"), "[package]\nname='other'\nversion='0.1.0'\nedition='2021'\n").unwrap();
            fs::write(top.join("other/src/lib.rs"), "#[test] fn other() {}\n").unwrap();
            fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['sample','other']\nresolver='2'\n").unwrap();
        }
        let output = std::process::Command::new(env!("CARGO")).current_dir(top)
            .args(["generate-lockfile", "--offline", "--manifest-path", "sample/Cargo.toml"]).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        if case == "refused-first-root" {
            fs::create_dir_all(top.join("other/src")).unwrap();
            fs::write(top.join("other/Cargo.toml"), "[package]\nname='other'\nversion='0.1.0'\nedition='2021'\n").unwrap();
            fs::write(top.join("other/src/lib.rs"), "#[test] fn other() {}\n").unwrap();
            let output = std::process::Command::new(env!("CARGO")).current_dir(top)
                .args(["generate-lockfile", "--offline", "--manifest-path", "other/Cargo.toml"]).output().unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        }
        let mut tracked: BTreeSet<String> = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/src/lib.rs"]
            .into_iter().map(String::from).collect();
        if case == "refused-first-root" || batch {
            tracked.extend(["other/Cargo.toml", "other/src/lib.rs"].into_iter().map(String::from));
        }
        if batch {
            tracked.remove("sample/Cargo.lock");
            tracked.extend(["Cargo.toml", "Cargo.lock"].into_iter().map(String::from));
        } else if case == "refused-first-root" {
            tracked.insert("other/Cargo.lock".into());
        }
        if listing_fault { tracked.extend(["sample/tests/a_first.rs", "sample/tests/z_fail.rs"].into_iter().map(String::from)); }
        tracer_fake::settle(top, Some(ctx.state));
        let second = std::sync::atomic::AtomicBool::new(false);
        let events = |_| {
            let file = if changed { Some("sample/src/lib.rs") }
                else if case == "batch-second-changed" && second.load(std::sync::atomic::Ordering::SeqCst) { Some("other/src/lib.rs") }
                else { None };
            if let Some(file) = file {
                let path = top.join(file);
                fs::write(&path, fs::read(&path).unwrap()).unwrap();
                cjin_rows::WatchedChanges { written: [file.to_string()].into(), ..Default::default() }
            } else { Default::default() }
        };
        let mut config = ctx.config.clone();
        if batch || case == "refused-first-root" { config.runners[0].roots.push("other".into()); }
        let watcher = legacy_watcher::LegacyWatcher(&events);
        let ctx = Execution { config: &config, tracked: &tracked, events: if changed || batch { Some(&watcher) } else { None }, ..ctx };
        let store = ObservedStore { refuse: refused, first_only: case == "refused-first-root", ..Default::default() };
        let cargo = Cargo::new(ctx).listing_only().with_build_reads(&store);
        if batch { cargo.prebuild_cargo(&["sample".into(), "other".into()]); }
        let result = cargo.list(&ctx.config.runners[0], "sample");
        if batch {
            assert!(result.is_ok(), "{case}: first listing failed: {:?}", result.err());
            second.store(true, std::sync::atomic::Ordering::SeqCst);
            let other = cargo.list(&ctx.config.runners[0], "other");
            if case == "batch-kept" {
                assert!(other.is_ok(), "{case}: second listing failed: {:?}", other.err());
            } else {
                assert!(matches!(&other, Err(ListingError::Pending { unkept: Some(cjin_runner::Unkept::Changed(file)), stop: None, .. })
                    if file == "other/src/lib.rs"), "{case}: {:?}", other.as_ref().err());
            }
            let keys = store.looked_up.lock().unwrap();
            for file in ["sample/src/lib.rs", "other/src/lib.rs"] {
                let matched: Vec<_> = keys.iter().filter(|(unit, _)| unit.contains("linked-unit:") && unit.contains(file)).collect();
                assert!(!matched.is_empty(), "{case}: no unit lookup for {file}: {keys:?}");
                let rows: Vec<_> = matched.iter().filter_map(|(unit, artifact)| store.memory.build_reads(unit, artifact).unwrap()).collect();
                if case == "batch-kept" {
                    assert!(rows.iter().flatten().any(|row| row.kind == cjin_rows::WT && row.name == file), "{case}: no reads for {file}: {rows:?}");
                } else {
                    assert!(rows.is_empty(), "{case}: stored reads for {file}: {rows:?}");
                }
            }
            return;
        }
        if refused {
            let listed = result.as_ref().unwrap_or_else(|e| panic!("{case}: refused listing: {e:?}"));
            assert!(listed.tests.iter().any(|id| id == "r:sample/unit/sample::sample"), "{case}: {:?}", listed.tests);
            if case == "refused-first-root" {
                let other = cargo.list(&ctx.config.runners[0], "other");
                assert!(other.is_ok(), "{case}: second root was replaced: {:?}", other.err());
                assert_eq!(store.writes.load(std::sync::atomic::Ordering::SeqCst), 1, "{case}");
            }
            let faults = cargo.faults_left();
            assert_eq!(faults.len(), 1, "{case}");
            assert_eq!(faults[0].fault.reason, "internal", "{case}");
            assert!(faults[0].cause.starts_with("a write reached a store Jin opened read-only and the store refused it ("), "{case}");
            assert!(ctx.permit.shut_at().is_some(), "{case}");
            let keys = store.looked_up.lock().unwrap();
            let sample: Vec<_> = keys.iter().filter(|(unit, _)| unit.contains("linked-unit:") && unit.contains("sample/src/lib.rs")).collect();
            assert!(!sample.is_empty(), "{case}: no sample unit lookup: {keys:?}");
            let kept: Vec<_> = sample.iter().filter_map(|(unit, artifact)| store.memory.build_reads(unit, artifact).unwrap()).collect();
            assert!(kept.is_empty(), "{case}: refused listing kept unit reads: {kept:?}");
            return;
        }
        if changed {
            assert!(matches!(&result, Err(ListingError::Pending { unkept: Some(cjin_runner::Unkept::Changed(file)), stop: None, .. })
                if file == "sample/src/lib.rs"), "{case}: {:?}", result.as_ref().err());
        } else if listing_fault {
            assert!(matches!(&result, Err(ListingError::Fatal(message))
                if message.starts_with("1:") && message.contains("z_fail")), "{case}: {:?}", result.as_ref().err());
            if untracked_fault {
                let Err(ListingError::Fatal(message)) = &result else { unreachable!() };
                let line = "sample/local was read by the Cargo build, and git does not track it.";
                assert_eq!(message.matches(line).count(), 1, "{case}: {message}");
                assert!(message.lines().any(|actual| actual == line), "{case}: {message}");
            }
        } else {
            assert!(result.is_ok(), "{case}: {:?}", result.as_ref().err());
        }
        let keys = store.looked_up.lock().unwrap();
        let sample: Vec<_> = keys.iter().filter(|(unit, _)| unit.contains("linked-unit:") && unit.contains("sample/src/lib.rs")).collect();
        assert!(!sample.is_empty(), "{case}: no sample unit lookup: {keys:?}");
        let rows: Vec<_> = sample.iter().filter_map(|(unit, artifact)| store.memory.build_reads(unit, artifact).unwrap()).collect();
        if changed || listing_fault {
            assert!(rows.is_empty(), "{case}: failed listing stored unit reads: {rows:?}");
        } else {
            assert!(rows.iter().flatten().any(|row| row.kind == cjin_rows::WT && row.name == "sample/src/lib.rs"),
                "{case}: kept listing did not store sample unit reads: {rows:?}");
        }
    });
}
