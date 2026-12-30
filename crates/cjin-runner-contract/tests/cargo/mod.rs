// codechi:test rit
use super::*;
use cjin_rows::WT;
use cjin_runner_cargo::Cargo;
use std::{env, fs, path::Path};
use tracer_fake::Fake;

#[cfg(unix)]
mod build_root;
mod builds_from;
mod list_fails;
mod lock_stale;
mod own_lock_listing;
#[cfg(unix)]
mod newer_rustc;
#[cfg(unix)]
mod presence;
mod read_only;
mod required_features;
mod review_k12;
mod review_k13;
mod untracked;

#[cfg(not(windows))]
const DOC: &str = "r:sample/doc/lib::src/lib.rs - answer (line 1)";
#[cfg(windows)]
const DOC: &str = r"r:sample/doc/lib::src\lib.rs - answer (line 1)";
const ID: &str = "r:sample/unit/sample::one";
const LIB: &str = r#"/// ```
/// assert_eq!(sample::answer(),42);
/// ```
pub fn answer() -> i32 { 42 }
#[test]
fn one() {
    std::io::Write::write_all(&mut std::io::stdout(), b"skip: needs git 2.46.0 first on PATH\n").unwrap();
    let dir = std::env::current_dir().unwrap();
    assert_eq!(dir, std::path::Path::new(&std::env::var_os("CARGO_MANIFEST_DIR").unwrap()));
    assert_eq!(std::env::current_exe().unwrap().parent().unwrap().parent().unwrap(), dir.parent().unwrap().join("state/staged"));
    assert_eq!(include_str!("../input"), "compiled");
}
#[test] fn two() { assert_eq!(std::fs::read_to_string("input").unwrap(), "compiled"); panic!("only_bad"); }
#[test] #[ignore] fn asked() {}
#[test] #[ignore] fn skipped() { panic!("asked_and_ran") }
"#;

/// Use the compiling toolchain even when the outer run gives the test a scratch home.
fn prepare(top: &Path) {
    let bin = Path::new(env!("CARGO")).parent().unwrap();
    fs::create_dir_all(top.join(".cargo")).unwrap();
    let config = format!(
        r#"[net]
offline = true
[build]
rustc = '{0}/rustc'
rustdoc = '{0}/rustdoc'
target-dir = '{1}/target'
jobs = 1
[profile.test]
debug = 0
incremental = false
codegen-units = 1
"#,
        bin.display(),
        top.display()
    );
    fs::write(top.join(".cargo/config.toml"), config).unwrap();
    fs::create_dir_all(top.join("sample/src")).unwrap();
    fs::write(top.join("sample/Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    fs::write(top.join("sample/src/lib.rs"), LIB).unwrap();
    fs::write(top.join("sample/input"), "compiled").unwrap();
}

fn generate_lock(top: &Path) {
    let output = std::process::Command::new(env!("CARGO"))
        .current_dir(top)
        .args(["generate-lockfile", "--offline", "--manifest-path", "sample/Cargo.toml"])
        .output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn cargo_run_file_asks_only_after_build_and_not_for_listing() {
    use cjin_runner::{Allowance, Budget, Ending, Permit, RunError};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    struct CountingBudget(AtomicUsize, bool);
    impl Budget for CountingBudget {
        fn fits(&self, _: Duration) -> bool { self.0.fetch_add(1, Ordering::SeqCst); self.1 }
        fn spend(&self) {}
    }

    if env::var_os("JIN_CARGO_PERMIT_FIXTURE").is_none() {
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        let path = env::var_os("PATH").unwrap();
        let home = tempfile::tempdir().unwrap();
        let output = std::process::Command::new(env::current_exe().unwrap())
            .args(["--exact", "cargo::cargo_run_file_asks_only_after_build_and_not_for_listing"])
            .env("JIN_CARGO_PERMIT_FIXTURE", "1")
            .env("PATH", env::join_paths([bin.to_path_buf()].into_iter().chain(env::split_paths(&path))).unwrap())
            .env("CARGO", env!("CARGO")).env("CARGO_NET_OFFLINE", "true")
            .env_remove("CARGO_TARGET_DIR").env("CARGO_HOME", home.path())
            .output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
        return;
    }

    let tracked = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs"];
    for (broken, accepted) in [(false, true), (true, true), (false, false)] {
        fixture("cargo", &tracked, |ctx| {
            let top = ctx.evaluator.top();
            prepare(top);
            if broken {
                fs::write(top.join("sample/src/lib.rs"), "compile_error!(\"build failed\");\n").unwrap();
            } else {
                let generated = (0..101).map(|i| format!("#[test] fn generated_{i:03}() {{}}\n")).collect::<String>();
                fs::write(top.join("sample/src/lib.rs"), format!("{LIB}\n{generated}")).unwrap();
            }
            generate_lock(top);
            tracer_fake::settle(top, Some(ctx.state));
            let budget = CountingBudget(AtomicUsize::new(0), accepted);
            let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
            let runner = Cargo::new(Execution { permit: &permit, ..ctx });
            let config = &ctx.config.runners[0];
            if broken {
                let case = TestCase::parse(ID, config).unwrap();
                assert!(runner.run_file(&[&case]).is_err());
                assert_eq!(budget.0.load(Ordering::SeqCst), 0);
                assert_eq!(permit.count(), 0);
                assert!(runner.run_file(&[&case]).is_err());
                assert_eq!(budget.0.load(Ordering::SeqCst), 0);
                assert_eq!(permit.count(), 0);
                assert_eq!(permit.first_granted(), None);
                return;
            }
            let cases: Vec<_> = (0..101).map(|i| {
                TestCase::parse(&format!("r:sample/unit/sample::generated_{i:03}"), config).unwrap()
            }).collect();
            let refs: Vec<_> = cases.iter().collect();
            if !accepted {
                assert!(matches!(runner.run_file(&refs), Err(RunError { ending: Ending::NeverStarted { stop: cjin_runner::StopKind::PassedOver, .. }, .. })));
                assert_eq!(budget.0.load(Ordering::SeqCst), 2);
                assert_eq!(permit.count(), 0);
                assert_eq!(permit.first_granted(), None);
                return;
            }
            let before = std::time::Instant::now();
            let results = runner.run_file(&refs).unwrap();
            assert_eq!(results.len(), 101);
            assert!(results.iter().all(|run| run.outcome == "pass"));
            assert_eq!(budget.0.load(Ordering::SeqCst), 1);
            assert_eq!(permit.count(), 1);
            let first = permit.first_granted();
            assert!(first.is_some_and(|at| at >= before), "{first:?}");
            let doc = TestCase::parse(DOC, config).unwrap();
            assert_eq!(runner.run_file(&[&doc]).unwrap()[0].outcome, "pass");
            assert_eq!(budget.0.load(Ordering::SeqCst), 2);
            assert_eq!(permit.count(), 2);
            assert_eq!(permit.first_granted(), first);
        });
    }
}

#[test]
fn cargo_lists_and_runs_one_case() {
    if env::var_os("JIN_CARGO_FIXTURE").is_none() {
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        let path = env::var_os("PATH").unwrap();
        let home = tempfile::tempdir().unwrap();
        let output = std::process::Command::new(env::current_exe().unwrap())
            .args(["--exact", "cargo::cargo_lists_and_runs_one_case"])
            .env("JIN_CARGO_FIXTURE", "1")
            .env("PATH", env::join_paths([bin.to_path_buf()].into_iter().chain(env::split_paths(&path))).unwrap())
            .env("CARGO", env!("CARGO")).env("CARGO_NET_OFFLINE", "true")
            .env_remove("CARGO_TARGET_DIR").env("CARGO_HOME", home.path())
            .output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
        return;
    }
    let tracked = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs"];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        generate_lock(top);
        tracer_fake::settle(top, Some(ctx.state));
        let config = &ctx.config.runners[0];
        let cargo = Cargo::new(ctx);
        let row = ctx.evaluator.now(WT, "sample/input");
        assert_eq!(row.hash, cjin_rows::blob_id(b"compiled"));
        let bad = "r:sample/unit/sample::two";
        let version = |program: &Path| {
            let output = std::process::Command::new(program).current_dir(top.join("sample")).arg("-V").output().unwrap();
            assert!(output.status.success());
            String::from_utf8(output.stdout).unwrap()
        };
        let driver = Path::new(env!("CARGO"));
        let rustc = version(&driver.with_file_name(format!("rustc{}", env::consts::EXE_SUFFIX)));
        let cargo_version = version(driver);
        let expected = [
            ("rustc", rustc.trim().strip_prefix("rustc ").unwrap()),
            ("cargo", cargo_version.trim().strip_prefix("cargo ").unwrap()),
        ];
        let unit = crate::versions::check_versions(&cargo, config, Path::new("sample"), || {
            cargo.prebuild_cargo(&config.roots.iter().map(|r| r.path.clone()).collect::<Vec<_>>());
            let meta = cargo.workspace_meta("sample").unwrap();
            assert!(std::sync::Arc::ptr_eq(&meta, &cargo.workspace_meta("sample").unwrap()));
            let target = Path::new(meta["target_directory"].as_str().unwrap());
            assert_eq!(target.parent().unwrap(), ctx.state.join("cargo-work"));
            assert!(target.is_dir());
            assert!(!top.join("target").exists());
            check(&cargo, config, ID, &[bad, DOC], &["r:sample/unit/sample::asked", "r:sample/unit/sample::skipped"], &row)
        }, Some(&expected));
        grouped::check_group(&cargo, config, ID, bad);
        let opened = cargo.run(&TestCase::parse(bad, config).unwrap()).unwrap();
        let compiled_in = opened.group.as_ref().is_some_and(|(_, _, members)| members.contains(&row));
        assert!(compiled_in, "include_str! puts sample/input among what the harness is built from: {:?}", opened.group);
        assert!(opened.rows.contains(&row), "a file the test opened while running was dropped from its reads because it is \
            also compiled in: {:?}", opened.rows);
        let source = ctx.evaluator.now(WT, "sample/src/lib.rs");
        let (name, _, built) = unit.group.clone().unwrap();
        assert!(built.contains(&source) && name.starts_with(cjin_rows::BUILT), "missing the compiled library from dep-info in {name}");
        assert!(!unit.rows.contains(&source), "what the test is built from is among what it read (ruling 69)");
        assert!(!unit.rows.iter().any(|r| r.name.starts_with("state/")));
        let doc = TestCase::parse(DOC, config).unwrap();
        let result = cargo.run(&doc).unwrap();
        assert_eq!(result.outcome, "pass", "{} {}", result.why, result.output);
        let (_, _, members) = result.group.unwrap();
        assert!(members.contains(&source));
        ignored_cases(&cargo, config);
        validated_copy_and_doctest_commands(ctx);
        an_exited_group_keeps_nothing_and_a_stopped_one_keeps_its_failures(ctx);
        assert!(!top.join("target").exists());
    });
}

fn ignored_cases(cargo: &Cargo<'_>, config: &RunnerConfig) {
    for (name, ids, expected, ran) in [
        ("picked passing", &["asked"][..], &["pass"][..], "test asked ... ok"),
        ("picked failing", &["skipped"], &["fail"], "asked_and_ran"),
        ("mixed", &["one", "skipped"], &["pass", "fail"], "asked_and_ran"),
        ("unpicked", &["one", "two"], &["pass", "fail"], "only_bad"),
    ] {
        let cases: Vec<_> = ids.iter().map(|id| TestCase::parse(&format!("r:sample/unit/sample::{id}"), config).unwrap()).collect();
        let runs = cargo.run_file(&cases.iter().collect::<Vec<_>>()).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        assert_eq!(runs.iter().map(|run| run.outcome.as_str()).collect::<Vec<_>>(), expected, "{name}: {runs:?}");
        assert!(runs.iter().any(|run| run.output.contains(ran)), "{name}: {runs:?}");
        if name == "unpicked" {
            assert!(runs.iter().all(|run| !run.output.contains("asked") && !run.output.contains("skipped")), "{name}: {runs:?}");
        }
    }
}

fn an_exited_group_keeps_nothing_and_a_stopped_one_keeps_its_failures(ctx: Execution) {
    let config = &ctx.config.runners[0];
    let printed = "\nrunning 2 tests\ntest two ... FAILED\n".to_string();
    let exited = cjin_tracer::Traced { code: Some(3), output: printed.clone(), ..Default::default() };
    let stopped = cjin_tracer::Traced {
        code: None, over_limit: Some(std::time::Instant::now()), output: printed, why: "stopped".into(), ..Default::default()
    };
    let tracer = Fake::new([exited, stopped]);
    let runner = Cargo::new(Execution { tracer: &tracer, ..ctx });
    let one = TestCase::parse(ID, config).unwrap();
    let two = TestCase::parse("r:sample/unit/sample::two", config).unwrap();
    let exited = runner.run_file(&[&one, &two]);
    assert!(matches!(exited, Err(RunError { ending: Ending::Unknown { reason: cjin_rows::Reason::Unclear, .. }, .. })), "exited: {exited:?}");
    match runner.run_file(&[&one, &two]) {
        Err(RunError { ending: Ending::Partial, kept, .. }) => {
            assert!(kept[0].is_none(), "stopped: {kept:?}");
            assert_eq!(kept[1].as_ref().map(|r| r.outcome.as_str()), Some("fail"), "stopped: {kept:?}");
        }
        other => panic!("stopped: the failure libtest reported was lost: {other:?}"),
    }
}

fn validated_copy_and_doctest_commands(ctx: Execution) {
    let top = ctx.evaluator.top();
    let config = &ctx.config.runners[0];
    let tracer = Fake::new([unseen(UNSEEN), unseen(UNSEEN), unseen(LOST), unseen(START)]);
    let runner = Cargo::new(Execution { tracer: &tracer, ..ctx });
    for (id, cause) in [(ID, UNSEEN), (DOC, UNSEEN), (ID, LOST), (ID, START)] {
        check_fault(&runner, config, id, cause);
        let notes = runner.notes();
        assert!(notes.iter().any(|note| note.contains(id) && note.contains(cause)), "{notes:?}");
    }
    let calls = tracer.calls.lock().unwrap();
    assert_eq!(calls.len(), 4);
    for call in calls.iter() {
        assert_eq!(call.keep, ctx.config.caller_env);
        assert_eq!(call.tools.as_deref(), ctx.tools);
    }
    let copy = Path::new(&calls[0].program);
    assert_eq!(copy.parent().unwrap().parent().unwrap(), ctx.state.join("staged"));
    let bytes = fs::read(copy).unwrap();
    let suffix = format!("-{}", &cjin_rows::blob_id(&bytes)[..16]);
    let original = copy.file_name().unwrap().to_str().unwrap().strip_suffix(&suffix).unwrap();
    let meta = runner.workspace_meta("sample").unwrap();
    let target = Path::new(meta["target_directory"].as_str().unwrap());
    assert_eq!(target.parent().unwrap(), ctx.state.join("cargo-work"));
    let built = find_binary(target, original).expect("compiled test in fixture target");
    assert_eq!(bytes, fs::read(built).unwrap());
    assert!(copy.metadata().unwrap().permissions().readonly());
    assert_eq!(calls[0].args, ["one", "--exact", "--include-ignored", "--test-threads=1"]);
    assert_eq!(calls[0].cwd, top.join("sample"));
    let homes: Vec<(String, String)> = [("CARGO_HOME", ".cargo"), ("RUSTUP_HOME", ".rustup")]
        .map(|(key, default)| (key.into(), env::var(key).unwrap_or_else(|_| {
            if cfg!(windows) {
                format!(r"{}\{default}", env::var("USERPROFILE").unwrap_or_default())
            } else {
                format!("{}/{default}", env::var("HOME").unwrap())
            }
        })))
        .into();
    let manifest = ("CARGO_MANIFEST_DIR".to_string(), top.join("sample").display().to_string());
    assert_eq!(calls[0].env, [vec![manifest], homes.clone()].concat());
    assert_eq!(calls[1].program, env!("CARGO"));
    assert_eq!(&calls[1].cwd, top);
    assert_eq!(calls[1].args, ["test", "--doc", "--manifest-path", top.join("sample").join("Cargo.toml").to_str().unwrap(), "--locked", "--", "1)"]);
    assert!(calls[1].env.contains(&("CARGO_TARGET_DIR".into(), target.display().to_string())));
    assert!(calls[1].env.contains(&("CARGO_INCREMENTAL".into(), "0".into())));
    for home in homes {
        assert!(calls[1].env.contains(&home));
    }
}

fn find_binary(dir: &Path, name: &str) -> Option<std::path::PathBuf> {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(binary) = find_binary(&path, name) {
                return Some(binary);
            }
        } else if entry.file_name() == name {
            return Some(path);
        }
    }
    None
}
