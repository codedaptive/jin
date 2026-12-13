//! Both real adapters use a scripted trace so nothing executes outside Jin.
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_execution::{Context, Evaluator};
use cjin_repo::Repo;
use cjin_rows::{Row, WT};
use cjin_runner::{Runner, TestRun};
use cjin_runner_cargo::Cargo;
use cjin_runner_pytest::Pytest;
use cjin_tracer::Traced;
use std::path::Path;

fn check(runner: &dyn Runner, config: &RunnerConfig, id: &str) {
    let found = runner.list(config, "sample").unwrap();
    assert_eq!(found.tests, [id]);
    assert!(!found.rows.is_empty());
    let case = TestCase::parse(id, config).unwrap();
    let result = runner.run(&case).unwrap();
    assert_eq!(result.refused, None);
    assert_eq!(result.outcome, "pass", "{}", result.why);
    assert!(!result.rows.is_empty());
}
fn context(dir: &Path, kind: &str, outputs: &[&str]) -> Context {
    let replies = outputs.iter().map(|s| Traced { code: Some(0), output: s.to_string(), ..Default::default() }).collect();
    let runner = RunnerConfig { name: "r".into(), kind: kind.into(), roots: vec!["sample".into()], program: None };
    Context {
        repo: Repo { top: dir.into(), id: "test".into() },
        config: JinConfig { runners: vec![runner], ..Default::default() },
        tracked: Default::default(),
        visible: Default::default(),
        evaluator: Evaluator::new(dir),
        state: dir.join("state"),
        tools: None,
        watch: None,
        tracer: Box::new(tracer_fake::Fake(std::sync::Mutex::new(replies))),
    }
}

#[test]
fn pytest_lists_and_runs_one_node() {
    let tmp = tempfile::tempdir().unwrap();
    let ctx = context(tmp.path(), "pytest", &["sample/test_a.py::one", "1 passed in 0.01s"]);
    check(&Pytest(&ctx), ctx.runner("r").unwrap(), "r:sample/test_a.py::one");
}
#[test]
fn fake_lists_and_runs_one_case() {
    let id = "r:sample/test_a.py::one";
    let row = Row::new(WT, "sample/test_a.py", "a");
    let result = TestRun {
        outcome: "pass".into(),
        why: String::new(),
        output: String::new(),
        duration_ms: 10,
        rows: vec![row.clone()],
        refused: None,
        group: None,
    };
    let runner = runner_fake::Fake { rows: vec![row], results: [(id.into(), result)].into() };
    let config = RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["sample".into()], program: None };
    check(&runner, &config, id);
}

#[test]
fn cargo_lists_and_runs_one_case() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let root = top.join("sample");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    std::fs::write(root.join("src/main.rs"), "fn main() {}\n#[test] fn one() {}").unwrap();
    let ctx = context(&top, "cargo", &["test one ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored"]);
    let cargo = Cargo::new(&ctx, cargo_output);
    assert!(std::sync::Arc::ptr_eq(&cargo.workspace_meta("sample").unwrap(), &cargo.workspace_meta("sample").unwrap()));
    cargo.prebuild_cargo(&["sample".into()]);
    check(&cargo, ctx.runner("r").unwrap(), "r:sample/unit/sample::one");
}

/// Simulate Cargo's process output without invoking a second build inside a test.
fn cargo_output(command: &mut std::process::Command) -> std::io::Result<std::process::Output> {
    use serde_json::json;
    let args: Vec<_> = command.get_args().map(|a| a.to_str().unwrap()).collect();
    let stdout = match args[0] {
        "-vV" => "host: test-target".to_owned(),
        "--list" => {
            assert_eq!(args, ["--list", "--format", "terse"]);
            "one: test\nother: benchmark".into()
        }
        op => {
            let root = command.get_current_dir().unwrap().join("sample");
            let manifest = root.join("Cargo.toml");
            let target = json!({"name":"sample","kind":["bin"]});
            match op {
                "metadata" => json!({"packages":[{"id":"sample","name":"sample","manifest_path":manifest,"targets":[target]}],
                    "resolve":{"nodes":[{"id":"sample","deps":[]}]}})
                .to_string(),
                "test" => {
                    assert!(args.contains(&"--no-run") && args.contains(&"--keep-going"));
                    assert!(args.windows(2).any(|a| a == ["-p", "sample"]));
                    let binary = root.join("target/sample");
                    std::fs::create_dir_all(binary.parent().unwrap())?;
                    std::fs::write(&binary, "artifact")?;
                    std::fs::write(binary.with_extension("d"), "sample: src/main.rs\n")?;
                    json!({"reason":"compiler-artifact","profile":{"test":true},
                           "manifest_path":manifest,"target":target,"executable":binary})
                    .to_string()
                }
                _ => panic!("unexpected command {command:?}"),
            }
        }
    };
    Ok(std::process::Output { status: Default::default(), stdout: stdout.into_bytes(), stderr: vec![] })
}
