// codechi:test zit
use super::*;
use cjin_tracer::Traced;
use store_memory::Memory;

#[test]
fn first_run_of_unknown_program_covers_the_tracked_tree() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    for root in ["a", "tool"] {
        fs::create_dir_all(top.join(root)).unwrap();
        fs::write(top.join(root).join("Cargo.toml"), format!("[package]\nname='{root}'\nversion='0.1.0'\n")).unwrap();
        fs::write(top.join(root).join("main.rs"), "source").unwrap();
    }
    fs::write(top.join("hidden"), "tracked but unread").unwrap();
    let target = work_folder(&dir, &top, "a");
    fs::create_dir_all(target.join("debug")).unwrap();
    let suite = target.join("debug/suite-a");
    fs::write(&suite, "built").unwrap();
    fs::write(suite.with_extension("d"), "suite-a: main.rs\n").unwrap();
    let tool = top.join("tool/target/debug/toolbin");
    fs::create_dir_all(tool.parent().unwrap()).unwrap();
    fs::write(&tool, "built").unwrap();
    let harness = json!({"name":"suite", "kind":["test"], "src_path":top.join("a/main.rs")});
    let a = json!({"id":"a-id", "name":"a", "manifest_path":top.join("a/Cargo.toml"), "targets":[harness]});
    let metadata = json!({"target_directory":top.join("target"), "workspace_members":["a-id"], "packages":[a],
        "resolve":{"nodes":[{"id":"a-id","deps":[]}]}});
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!(r#"echo "$*" >> calls
case "$*" in
  *"{}/a/Cargo.toml"*) echo '{metadata}' ;;
  *) exit 1 ;;
esac"#, top.display()));
    let artifact = json!({"reason":"compiler-artifact", "package_id":"a-id", "profile":{"test":true},
        "manifest_path":top.join("a/Cargo.toml"), "target":harness, "executable":suite});
    let build = Traced { code: Some(0), output: artifact.to_string(), ..Default::default() };
    let pass = Traced { code: Some(0), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed\n".into(),
        reads: [tool.clone()].into(),
        processes: [(2, cjin_tracer::Process { parent: 1, image: tool, paths: Default::default() })].into(),
        ..Default::default() };
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let store = Memory::default();
    let replies = command_fixture::cached(&store, &build, &build, |_| vec![build.clone(), pass]);
    let tracer = tracer_fake::Fake::new(replies);
    let tracked = ["a/Cargo.toml", "a/main.rs", "tool/Cargo.toml", "tool/main.rs", "hidden"].map(String::from).into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &tracked, events: None, tools: None };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    runner.prebuild_selected(&[(case.clone(), Vec::new())], 1).unwrap();
    let run = runner.run(&case).unwrap();
    assert_eq!(run.outcome, "pass");
    let notes = runner.notes();
    assert!(notes.iter().any(|line| line.contains("toolbin") && line.contains("inputs not known")), "{notes:?}");
    for file in &tracked {
        assert!(run.rows.iter().chain(run.group.iter().flat_map(|group| group.2.iter())).any(|row| row.kind == WT && &row.name == file), "{file}: {run:?}");
    }
    let hidden = run.rows.iter().chain(run.group.iter().flat_map(|group| group.2.iter()))
        .find(|row| row.kind == WT && row.name == "hidden").unwrap();
    fs::write(top.join("hidden"), "changed").unwrap();
    evaluator.forget();
    assert_ne!(*hidden, evaluator.now(WT, "hidden"));
}
