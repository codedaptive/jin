// codechi:test zit
#![cfg(unix)]
#[path = "commands/command_fixture.rs"]
mod command_fixture;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::{RowSource, OUT, WT};
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use command_fixture::{fixture, script};
use serde_json::json;
use std::fs;

#[test]
fn manifest_and_config_rows_make_the_result_stale() {
    let Some(dir) = fixture() else { return };
    if std::env::var_os("JIN_MANIFEST_ROWS_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap(), "--nocapture"])
            .env("JIN_MANIFEST_ROWS_CHILD", "1")
            .env("CARGO_HOME", dir.join("cargo-home"))
            .output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stdout}\n{stderr}");
        return;
    }

    fs::create_dir_all(dir.join("work")).unwrap();
    let cases = [
        ("package", "a", "", "a/Cargo.toml", WT, true, false),
        ("nested package", "crates/x", "", "crates/x/Cargo.toml", WT, true, false),
        ("workspace at top", "a", "", "Cargo.toml", WT, true, false),
        ("nested workspace", "ws/a", "ws", "ws/Cargo.toml", WT, true, false),
        ("config toml", "a", "", ".cargo/config.toml", WT, true, false),
        ("legacy config", "a", "", ".cargo/config", WT, true, false),
        ("package config excluded", "a", "", "a/.cargo/config.toml", WT, false, false),
        ("declared ancestor config", "a", "", "ancestor", OUT, true, true),
        ("undeclared ancestor config", "a", "", "ancestor", OUT, false, false),
        ("declared outer workspace manifest", "a", "", "outer-manifest", OUT, true, true),
        ("undeclared outer workspace manifest", "a", "", "outer-manifest", OUT, false, false),
        ("declared cargo home config", "a", "", "cargo-home", OUT, true, true),
        ("undeclared cargo home config", "a", "", "cargo-home", OUT, false, false),
        ("lock file", "a", "", "Cargo.lock", WT, false, false),
    ];
    let mut results = Vec::new();
    let mut failed = false;
    for (index, (label, root, workspace, file, kind, required, declared)) in cases.into_iter().enumerate() {
        let outer = dir.join(format!("case-{index}"));
        let top = outer.join("work");
        let package = top.join(root);
        let workspace_dir = top.join(workspace);
        let home = dir.join("cargo-home");
        fs::create_dir_all(package.join("src")).unwrap();
        fs::create_dir_all(top.join(".cargo")).unwrap();
        fs::create_dir_all(outer.join(".cargo")).unwrap();
        fs::create_dir_all(top.join("target")).unwrap();
        fs::create_dir_all(&home).unwrap();
        fs::write(package.join("Cargo.toml"), "[package]\nname = 'a'\nversion = '0.1.0'\n").unwrap();
        fs::write(workspace_dir.join("Cargo.toml"), "[workspace]\n").unwrap();
        fs::write(package.join("src/lib.rs"), "source").unwrap();
        let path = match file {
            "ancestor" => outer.join(".cargo/config.toml"),
            "outer-manifest" => outer.join("Cargo.toml"),
            "cargo-home" => home.join("config.toml"),
            _ => top.join(file),
        };
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        if file.ends_with("config") || file.ends_with("config.toml") || file == "ancestor" || file == "cargo-home" || file == "Cargo.lock" {
            fs::write(&path, "[build]\njobs = 1\n").unwrap();
        } else if file == "outer-manifest" {
            fs::write(&path, "[workspace]\n").unwrap();
        }
        tracer_fake::settle(&dir, None);
        let name = if kind == OUT { path.to_string_lossy().into_owned() } else { file.to_owned() };
        let binary = top.join("suite");
        let manifest = package.join("Cargo.toml");
        let target = json!({"name":"suite","kind":["test"],"src_path":package.join("src/lib.rs")});
        let mut metadata = json!({"target_directory":top.join("target"),"packages":[
            {"id":"a","name":"a","manifest_path":manifest,"targets":[target]}],
            "resolve":{"nodes":[{"id":"a","deps":[]}]}});
        if matches!(label, "workspace at top" | "nested workspace") {
            metadata["workspace_root"] = json!(workspace_dir);
        }
        let artifact = json!({"reason":"compiler-artifact","package_id":"a","profile":{"test":true},
            "manifest_path":manifest,"target":target,"executable":binary});
        script(&dir.join("work/rustc"), "echo 'host: test-target'");
        script(&dir.join("work/cargo"), &format!("case \"$1 $2\" in\n  'metadata --format-version') echo '{metadata}' ;;\n  'build --profile') echo '{artifact}' ;;\n  'test --doc') exit 0 ;;\n  *) exit 1 ;;\nesac"));
        script(&binary, "exit 0");
        fs::write(binary.with_extension("d"), format!("suite: {}/src/lib.rs\n", package.display())).unwrap();
        tracer_fake::settle(&dir, None);
        let config = JinConfig { runners: vec![RunnerConfig {
            name: "r".into(), kind: "cargo".into(), roots: vec![root.into()], program: None,
        }], ..Default::default() };
        let outside = if declared { vec![path.parent().unwrap().to_string_lossy().into_owned()] } else { vec![] };
        let evaluator = Evaluator::new(&top).with_outside(&outside, None).set_up().unwrap();
        let tracer = tracer_fake::Fake::new([Default::default(), Default::default()]);
        let mut tracked = std::collections::BTreeSet::from([
            format!("{root}/Cargo.toml"), format!("{root}/src/lib.rs"),
        ]);
        if kind == WT { tracked.insert(file.to_owned()); }
        let state = outer.join("state");
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer,
            tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let runner = Cargo::new(ctx);
        let case = TestCase::parse(&format!("r:{root}/test/suite::one"), &config.runners[0]).unwrap();
        let outcome = match runner.run(&case) {
            Err(error) => Err(format!("runner failed: {error:?}")),
            Ok(run) => {
                let row = run.rows.iter().chain(run.group.iter().flat_map(|group| &group.2))
                    .find(|row| row.kind == kind && row.name == name);
                match (required, row) {
                    (true, None) => Err(format!("missing {kind} row {name}")),
                    (false, Some(_)) => Err(format!("unexpected {kind} row {name}")),
                    (true, Some(row)) => {
                        fs::write(&path, "changed contents\n").unwrap();
                        evaluator.forget();
                        if evaluator.current(row) == row.hash { Err(format!("{kind} row {name} did not become stale")) } else { Ok(()) }
                    }
                    (false, None) => Ok(()),
                }
            }
        };
        match outcome {
            Ok(()) => results.push(format!("{label}: green")),
            Err(error) => { failed = true; results.push(format!("{label}: red: {error}")); }
        }
    }
    assert!(!failed, "{}", results.join("\n"));
}
