// codechi:test rit
#[cfg(unix)]
#[path = "swift/fake.rs"]
mod fake;

use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{ListingError, RunError, Runner};
use cjin_runner_cargo::{package_roots, Cargo};
use std::fs;

const ROOTS: [&str; 5] = ["empty", "sample", "sparse", "deleted", "unlisted"];
const CARGO: &str = "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n";

fn repository(top: &std::path::Path, manifest: &str) {
    let sparse = format!("sparse/{manifest}");
    let deleted = format!("deleted/{manifest}");
    for path in [&sparse, &deleted] {
        fs::create_dir_all(top.join(path).parent().unwrap()).unwrap();
        fs::copy(top.join("sample").join(manifest), top.join(path)).unwrap();
    }
    fs::create_dir_all(top.join("unlisted/src")).unwrap();
    fs::write(top.join("unlisted/src/lib.rs"), "").unwrap();
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git").current_dir(top)
            .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", top.join("gitconfig"))
            .args(["-c", "user.name=Jin", "-c", "user.email=jin@example.invalid"])
            .args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
    };
    git(&["init"]);
    git(&["add", "."]);
    git(&["commit", "-m", "packages"]);
    git(&["update-index", "--skip-worktree", &sparse, "unlisted/src/lib.rs"]);
    fs::remove_file(top.join(sparse)).unwrap();
    fs::remove_file(top.join("unlisted/src/lib.rs")).unwrap();
    fs::remove_file(top.join(deleted)).unwrap();
}

fn no_package(text: &str, root: &str, manifest: &str) {
    let fact = text.lines().next().unwrap();
    assert!(fact.starts_with("4:") && fact.contains(root) && fact.contains(manifest), "{text}");
    assert_eq!(text.lines().last().unwrap(), format!(
        "tool fault: no-package; slower path: the {manifest} added at {root}, or {root} taken out of the runner's roots in jin.toml"
    ));
}

fn listings(runner: &dyn Runner, config: &RunnerConfig, manifest: &str, id: &str) {
    for root in ROOTS {
        match (root, runner.list(config, root)) {
            ("empty" | "deleted", Err(ListingError::Fatal(text))) => no_package(&text, root, manifest),
            ("sample", Ok(found)) => assert_eq!(found.tests, [id]),
            ("sparse" | "unlisted", Err(ListingError::Pending { message, tracer_fault: false, tests })) => {
                assert!(message.contains("left out") && !message.contains("no-package"), "{message}");
                assert!(message.contains(&format!("{root}/{manifest}")) && tests.is_empty());
            }
            (_, result) => panic!("{root}: unexpected listing, error: {:?}", result.err()),
        }
    }
    let run = |root| runner.run(&TestCase::parse(&id.replacen("sample", root, 1), config).unwrap()).err();
    match run("empty") {
        Some(RunError::Fatal(text)) => no_package(&text, "empty", manifest),
        other => panic!("empty: {other:?}"),
    }
    assert_eq!(run("sparse"), Some(RunError::LeftOut(format!("sparse/{manifest}"))));
    assert_eq!(run("unlisted"), Some(RunError::LeftOut(format!("unlisted/{manifest}"))));
}

#[test]
fn cargo_lists_each_root_independently() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    fs::create_dir(top.join("empty")).unwrap();
    fs::create_dir_all(top.join("sample/src")).unwrap();
    fs::write(top.join("sample/Cargo.toml"), CARGO).unwrap();
    fs::write(top.join("sample/src/lib.rs"), "#[test] fn one() {}\n").unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers = ['sample']\n").unwrap();
    repository(&top, "Cargo.toml");
    let visible = ["Cargo.toml", "sample/Cargo.toml", "sample/src/lib.rs"].map(String::from);
    let tracked = visible.iter().cloned().chain(["sparse/Cargo.toml".into(), "deleted/Cargo.toml".into(), "unlisted/src/lib.rs".into()]).collect();
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: ROOTS.map(Into::into).into(), program: None };
    let jin = JinConfig { runners: vec![config.clone()], ..Default::default() };
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let tracer = tracer_fake::Fake::new([]);
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &tracer, tools: None, events: None };
    let visible = visible.into();
    let runner = Cargo::new(ctx, &visible);
    runner.prebuild_cargo(&ROOTS.map(String::from));
    listings(&runner, &config, "Cargo.toml", "r:sample/unit/sample::one");
}

#[cfg(unix)]
#[test]
fn swift_lists_each_root_independently() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    fs::create_dir(top.join("empty")).unwrap();
    let visible = fake::tree(&top, &[("sample/Package.swift", "import PackageDescription\n"), ("sample/Tests/T/T.swift", "import XCTest\n")]);
    repository(&top, "Package.swift");
    let mut tracked = visible.clone();
    tracked.insert("deleted/Package.swift".into());
    tracked.insert("sparse/Package.swift".into());
    tracked.insert("unlisted/src/lib.rs".into());
    let answer = fake::Answer {
        root: "sample",
        described: Some(r#"{"dependencies":[],"products":[],"targets":[{"type":"test","name":"T","c99name":"T","path":"Tests/T","sources":["T.swift"]}]}"#.into()),
        dumped: Some(r#"{"dependencies":[],"products":[],"targets":[{"name":"T","type":"test","path":"Tests/T","dependencies":[],"exclude":[]}]}"#.into()),
    };
    let (program, log) = fake::driver(&top, &[answer], "T.T/testOne\n", "echo \"Test Case '-[T.T testOne]' passed (0.001 seconds).\"\n");
    let (config, jin) = fake::config(&ROOTS, &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let tracer = tracer_fake::Fake::new([]);
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &tracer, tools: None, events: None };
    let at = cjin_ting::Declaration { path: "sample/Tests/T/T.swift".into(), qualified: "T::testOne".into() };
    let ting = ting_fake::Fake { declarations: [("testOne".into(), vec![at])].into(), ..Default::default() };
    let runner = cjin_runner_swift::Swift::new(ctx, &visible, Some(&ting), 1);
    let cases = ["empty", "deleted", "sparse", "sample"].map(|root| {
        (TestCase::parse(&format!("r:{root}/Tests/T/T.swift::T.T/testOne"), &config).unwrap(), Vec::new())
    });
    let error = runner.prepare(&cases, 1).expect_err("missing packages must be reported");
    assert!(error.starts_with("4:"), "{error}");
    assert!(error.lines().any(|line| line.contains("deleted") && line.contains("Package.swift")), "{error}");
    assert!(error.lines().any(|line| line.contains("tool fault: no-package") && line.contains("deleted")), "{error}");
    assert_eq!(error.lines().last(), Some("tool fault: no-package; slower path: the Package.swift added at empty, or empty taken out of the runner's roots in jin.toml"));
    let log = fs::read_to_string(log).unwrap();
    assert!(log.contains("/sample build --build-tests"), "{log}");
    assert!(["empty", "sparse", "deleted", "unlisted"].iter().all(|root| !log.contains(&format!("/{root} build"))), "{log}");
    assert!(runner.run_file(&[&cases[3].0]).is_ok());
    listings(&runner, &config, "Package.swift", "r:sample/Tests/T/T.swift::T.T/testOne");
}

#[cfg(unix)]
#[test]
fn swift_prepare_builds_other_packages_when_git_fails() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    fs::write(top.join(".git"), "garbage").unwrap();
    fs::create_dir(top.join("empty")).unwrap();
    let visible = fake::tree(&top, &[("sample/Package.swift", "import PackageDescription\n"), ("sample/Tests/T/T.swift", "import XCTest\n")]);
    let answer = fake::Answer {
        root: "sample",
        described: Some(r#"{"dependencies":[],"products":[],"targets":[{"type":"test","name":"T","c99name":"T","path":"Tests/T","sources":["T.swift"]}]}"#.into()),
        dumped: Some(r#"{"dependencies":[],"products":[],"targets":[{"name":"T","type":"test","path":"Tests/T","dependencies":[],"exclude":[]}]}"#.into()),
    };
    let (program, log) = fake::driver(&top, &[answer], "T.T/testOne\n", "");
    let (config, jin) = fake::config(&["empty", "sample"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone());
    let tracer = tracer_fake::Fake::new([]);
    let ctx = Execution { config: &jin, tracked: &visible, evaluator: &evaluator, state: &state, tracer: &tracer, tools: None, events: None };
    let runner = cjin_runner_swift::Swift::new(ctx, &visible, None, 1);
    let cases = ["empty", "sample"].map(|root| {
        (TestCase::parse(&format!("r:{root}/Tests/T/T.swift::T.T/testOne"), &config).unwrap(), Vec::new())
    });
    let error = runner.prepare(&cases, 1).expect_err("git failure must be reported");
    assert!(error.starts_with("4:"), "{error}");
    assert_eq!(error.lines().last(), Some("tool fault: git; slower path: the same command once git answers"));
    let log = fs::read_to_string(log).unwrap();
    assert!(log.contains("/sample build --build-tests"), "{log}");
    assert!(!log.contains("/empty build"), "{log}");
}

#[test]
fn package_roots_keeps_empty_and_absent_folders_beside_a_package() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path();
    fs::create_dir(top.join("empty")).unwrap();
    fs::create_dir(top.join("sample")).unwrap();
    fs::write(top.join("sample/Cargo.toml"), CARGO).unwrap();
    assert_eq!(package_roots(top, &["empty", "sample", "sparse"].map(String::from)).unwrap(), ["empty", "sample", "sparse"]);
}
