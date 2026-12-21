// codechi:test rit
use super::*;
use cjin_rows::WT;
use cjin_runner_cargo::Cargo;
use std::time::{Duration, Instant};
use std::{env, fs, path::Path};
use tracer_fake::Fake;

mod builds_from;
mod doc_build_once;
mod holder_after_edit;
mod lock_stale;
mod off_target_folders;
mod required_features;
mod review_k12;
mod review_k13;
mod untracked;
mod zit_mounted;

const DOC: &str = "r:sample/doc/lib::src/lib.rs - answer (line 1)";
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
    assert_eq!(std::env::current_exe().unwrap().parent().unwrap().parent().unwrap(), dir.parent().unwrap().join("state/bin"));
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
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(top.join("sample/Cargo.toml"))
        .current_dir(top)
        .output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn cargo_listing_preserves_fatal_metadata_fault() {
    use cjin_runner::ListingError;
    use std::os::unix::fs::PermissionsExt;

    if !review_k12::isolated("cargo::cargo_listing_preserves_fatal_metadata_fault") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        let config = &ctx.config.runners[0];
        let cargo = Cargo::new(ctx).listing_only();
        cargo.prebuild_cargo(&["sample".into()], Instant::now() + Duration::from_secs(3600));
        fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['sample']\n").unwrap();
        let tool = top.join("cargo-fault");
        fs::write(&tool, "#!/bin/sh\nprintf '!'\n").unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
        env::set_var("CARGO", &tool);
        let error = match cargo.list(&crate::listing_call(config, "sample")) {
            Err(error) => error,
            Ok(_) => panic!("listing unexpectedly succeeded"),
        };
        assert!(matches!(&error, ListingError::Fatal(message)
            if message == "4:cargo metadata: expected value at line 1 column 1"), "{error:?}");
    });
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
        let config = &ctx.config.runners[0];
        let cargo = Cargo::new(ctx);
        cargo.prebuild_cargo(&config.roots.iter().map(|r| r.path.clone()).collect::<Vec<_>>(), Instant::now() + Duration::from_secs(3600));
        let meta = cargo.workspace_meta("sample", None).unwrap();
        assert!(std::sync::Arc::ptr_eq(&meta, &cargo.workspace_meta("sample", None).unwrap()));
        let target = Path::new(meta["target_directory"].as_str().unwrap());
        assert_eq!(target.parent().unwrap(), ctx.state.join("cargo-work"));
        assert!(target.is_dir());
        assert!(!top.join("target").exists());
        let row = ctx.evaluator.now(WT, "sample/input");
        assert_eq!(row.hash, cjin_rows::blob_id(b"compiled"));
        let bad = "r:sample/unit/sample::two";
        let unit = check(&cargo, config, ID, &[bad, DOC], &["r:sample/unit/sample::asked", "r:sample/unit/sample::skipped"], &row);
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
        reported_failures_survive_an_unfinished_group(ctx);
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

fn reported_failures_survive_an_unfinished_group(ctx: Execution) {
    let config = &ctx.config.runners[0];
    let printed = "\nrunning 2 tests\ntest two ... FAILED\n".to_string();
    let exited = cjin_tracer::Traced { code: Some(3), output: printed.clone(), ..Default::default() };
    let stopped = cjin_tracer::Traced { code: None, over_limit: true, output: printed, why: "stopped".into(), ..Default::default() };
    let tracer = Fake::new([exited, stopped]);
    let runner = Cargo::new(Execution { tracer: &tracer, ..ctx });
    let one = TestCase::parse(ID, config).unwrap();
    let two = TestCase::parse("r:sample/unit/sample::two", config).unwrap();
    for how in ["exited", "stopped"] {
        match runner.run_file(&[&one, &two]) {
            Err(RunError::Partial(kept)) => {
                assert!(kept[0].is_none(), "{how}: {kept:?}");
                assert_eq!(kept[1].as_ref().map(|r| r.outcome.as_str()), Some("fail"), "{how}: {kept:?}");
            }
            other => panic!("{how}: the failure libtest reported was lost: {other:?}"),
        }
    }
}

fn validated_copy_and_doctest_commands(ctx: Execution) {
    let top = ctx.evaluator.top();
    let config = &ctx.config.runners[0];
    let tracer = Fake::new([unseen(UNSEEN), unseen(UNSEEN), unseen(LOST), unseen(START)]);
    let runner = Cargo::new(Execution { tracer: &tracer, ..ctx });
    for (id, cause) in [(ID, UNSEEN), (DOC, UNSEEN), (ID, LOST), (ID, START)] {
        check_fault(&runner, config, id, cause);
        assert_fault_note(&runner.notes(), id, cause);
    }
    let calls = tracer.calls.lock().unwrap();
    assert_eq!(calls.len(), 4);
    for call in calls.iter() {
        assert_eq!(call.keep, ctx.config.caller_env);
    }
    let copy = Path::new(&calls[0].program);
    let run = copy.parent().unwrap();
    assert_eq!(run.parent().unwrap(), ctx.state.join("bin"));
    assert!(run.file_name().unwrap().as_encoded_bytes().starts_with(b"run-"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(copy.metadata().unwrap().permissions().mode() & 0o777, 0o555);
    }
    let bytes = fs::read(copy).unwrap();
    let original = copy.file_name().unwrap().to_str().unwrap();
    let meta = runner.workspace_meta("sample", None).unwrap();
    let target = Path::new(meta["target_directory"].as_str().unwrap());
    assert_eq!(target.parent().unwrap(), ctx.state.join("cargo-work"));
    let built = find_binary(target, original).expect("compiled test in fixture target");
    assert_eq!(bytes, fs::read(built).unwrap());
    assert!(copy.metadata().unwrap().permissions().readonly());
    assert_eq!(calls[0].args, ["one", "--exact", "--include-ignored", "--test-threads=1"]);
    assert_eq!(calls[0].cwd, top.join("sample"));
    assert_run_env(ctx, &calls[0].env, &[("CARGO_MANIFEST_DIR".into(), top.join("sample").display().to_string())]);
    assert_eq!(calls[1].program, env!("CARGO"));
    assert_eq!(&calls[1].cwd, top);
    let manifest = top.join("sample/Cargo.toml");
    let package = meta["packages"].as_array().unwrap().iter()
        .find(|p| p["manifest_path"].as_str() == manifest.to_str()).unwrap()["id"].as_str().unwrap();
    assert_eq!(calls[1].args, ["test", "--doc", "--manifest-path", manifest.to_str().unwrap(), "-p", package, "--locked", "--", "1)"]);
    assert!(calls[1].env.contains(&("CARGO_TARGET_DIR".into(), target.display().to_string())));
    assert!(calls[1].env.contains(&("CARGO_INCREMENTAL".into(), "0".into())));
    for (key, default) in [("CARGO_HOME", ".cargo"), ("RUSTUP_HOME", ".rustup")] {
        let expected = env::var(key).unwrap_or_else(|_| format!("{}/{default}", env::var("HOME").unwrap()));
        assert!(calls[1].env.contains(&(key.into(), expected)));
    }
}

pub(super) fn assert_run_env(ctx: Execution, actual: &[(String, String)], expected: &[(String, String)]) {
    if cfg!(target_os = "macos") {
        let (command, trace) = actual.split_at(expected.len());
        assert_eq!(command, expected);
        assert_eq!(trace.len(), 2);
        assert_eq!(trace[0], ("JIN_SYSTEM_TOOLS".into(), "*".into()));
        assert_eq!(trace[1].0, "JIN_BUILT");
        let mut folders = env::split_paths(&trace[1].1);
        for folder in [ctx.evaluator.top(), ctx.state] {
            assert_eq!(folders.next(), Some(folder.canonicalize().unwrap_or_else(|_| folder.to_owned())), "{trace:?}");
        }
    } else {
        assert_eq!(actual, expected);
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
