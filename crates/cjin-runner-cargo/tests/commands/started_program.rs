// codechi:test zit
use super::*;
use cjin_runner::{Ending, RunError};
use super::command_fixture::{cached, report, workspace};
use cjin_store::BuildReads;
use cjin_tracer::Traced;
use store_memory::Memory;

#[test]
fn failed_test_covers_started_workspace_program_in_caller_target() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let work = template(&dir, "");
    let (_, build) = workspace(&top, "a", &work);
    fs::write(work.join("debug/suite-a.d"), "suite: a/check.rs").unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers = ['a', 'tools/helper']\n").unwrap();
    fs::write(top.join("a/Cargo.toml"), "[package]\nname = 'a'\nversion = '0.1.0'\n").unwrap();
    let helper = top.join("tools/helper");
    fs::create_dir_all(helper.join("src")).unwrap();
    fs::write(helper.join("Cargo.toml"), "[package]\nname = 'helper'\nversion = '0.1.0'\n").unwrap();
    fs::write(helper.join("src/main.rs"), "fn main() {}\n").unwrap();
    tracer_fake::settle(&dir, None);
    let program = dir.join("product/debug/helper");
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::write(&program, "built").unwrap();
    let metadata = json!({
        "workspace_root": top,
        "target_directory": dir.join("product"),
        "workspace_members": ["a", "helper"],
        "packages": [
            {"id":"a", "name":"a", "manifest_path":top.join("a/Cargo.toml"),
             "targets":[{"name":"suite", "kind":["test"]}, {"name":"the-program", "kind":["bin"], "src_path":top.join("a/main.rs")}]},
            {"id":"helper", "name":"helper", "manifest_path":helper.join("Cargo.toml"),
             "targets":[{"name":"helper", "kind":["bin"], "src_path":helper.join("src/main.rs")}]}
        ],
        "resolve":{"nodes":[{"id":"a", "deps":[]}, {"id":"helper", "deps":[]}]}
    });
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("case \"$*\" in\n*helper*) exit 1 ;;\nmetadata*) echo '{metadata}' ;;\n*) exit 1 ;; esac"));
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let store = Memory::default();
    fs::write(program.with_extension("d"), "helper: tools/helper/src/main.rs").unwrap();
    let artifact = json!({"reason":"compiler-artifact", "package_id":"helper", "profile":{"test":false},
        "manifest_path":helper.join("Cargo.toml"), "target":{"name":"helper", "kind":["bin"],
        "src_path":helper.join("src/main.rs")}, "executable":program, "filenames":[program]});
    let output = artifact.to_string();
    let key = output.replace(&dir.join("product").to_string_lossy().to_string(), "$TARGET")
        .replace(&top.to_string_lossy().to_string(), "$TOP");
    store.save_build_reads(&format!("{}linked-unit:{key}", cjin_store::CARGO_EVIDENCE), &cjin_rows::blob_id(b"built"),
        &[cjin_rows::Row::new(WT, "missing", cjin_rows::ABSENT)]).unwrap();
    let mut run = report(&program);
    run.programs.insert(program, cjin_rows::blob_id(b"built"));
    run.code = Some(101);
    run.output = "test one ... FAILED\ntest result: FAILED. 0 passed; 1 failed".into();
    let helper_build = Traced { code: Some(0), output, ..Default::default() };
    let runs = cached(&store, &build, &build, |_| vec![run, Traced { code: Some(1), ..Default::default() }, helper_build]);
    let tracer = BuildTracer::new([build].into_iter().chain(runs));
    let tracked = ["tools/helper/Cargo.toml".into(), "tools/helper/src/main.rs".into()].into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    tracer_fake::settle(&dir, None);
    runner.prebuild_cargo(&["a".into()]);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    let run = match runner.run(&case) {
        Ok(run) => run,
        Err(RunError { ending: Ending::Partial, kept, .. }) => kept.into_iter().flatten().next().expect("a kept run"),
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(run.outcome, "fail");
    assert!(run.group.iter().any(|(_, _, rows)| rows.iter().any(|row| row.kind == WT && row.name == "tools/helper/src/main.rs")), "{run:?}");
    let calls = tracer.fake.calls.lock().unwrap();
    let helper_build = calls.iter().find(|call| call.args.windows(2).any(|args| args == ["-p", "helper"]))
        .expect("helper build");
    assert!(helper_build.args.windows(2).any(|args| args == ["--manifest-path", &top.join("a/Cargo.toml").to_string_lossy()]));
    assert!(helper_build.args.contains(&"--bins".to_string()));
}
