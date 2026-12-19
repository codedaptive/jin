// codechi:test rit
use super::*;

#[test]
fn second_holder_builds_in_suffixed_target() {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().canonicalize().unwrap();
    let top = state.join("work");
    fs::create_dir_all(top.join("sample/src")).unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers = ['sample']\n").unwrap();
    fs::write(top.join("sample/Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    fs::write(top.join("sample/src/lib.rs"), "#[test] fn one() {}\n").unwrap();
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let tracer = tracer_fake::Fake::new([]);
    let tracked = ["Cargo.toml", "sample/Cargo.toml", "sample/src/lib.rs"].map(String::from).into();
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &tracer, tools: None, events: None };
    let first = Cargo::new(ctx, &tracked);
    let second = Cargo::new(ctx, &tracked);
    let base = work_folder(&state, &top, "");
    for (runner, suffix) in [(&first, ""), (&second, "-1")] {
        let found = runner.list(&config.runners[0], "sample").unwrap();
        assert_eq!(found.tests, ["r:sample/unit/sample::one"]);
        let target = format!("{}{suffix}", base.display());
        assert_eq!(runner.workspace_meta("sample").unwrap()["target_directory"], target);
    }
}
