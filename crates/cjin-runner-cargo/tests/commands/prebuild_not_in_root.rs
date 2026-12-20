// codechi:test zit
use super::*;
use cjin_store::BuildReads;
use cjin_tracer::Traced;
use store_memory::Memory;

fn prebuild_not_in_root(row: u8) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    for root in ["a", "b", "tool"].into_iter().chain((row == 4).then_some("c")) {
        fs::create_dir_all(top.join(root)).unwrap();
        fs::write(top.join(root).join("Cargo.toml"), format!("[package]\nname='{root}'\nversion='0.1.0'\n")).unwrap();
        fs::write(top.join(root).join("main.rs"), "source").unwrap();
    }
    fs::write(top.join("hidden"), "tracked but unread").unwrap();
    let a_target = work_folder(&dir, &top, "a");
    let owner_target = work_folder(&dir, &top, if row == 1 { "a" } else { "b" });
    fs::create_dir_all(a_target.join("debug")).unwrap();
    fs::create_dir_all(owner_target.join("debug")).unwrap();
    let suite = a_target.join("debug/suite-a");
    let tool = owner_target.join("debug/toolbin");
    fs::write(&suite, "built").unwrap();
    fs::write(&tool, "built").unwrap();
    fs::write(suite.with_extension("d"), "suite-a: main.rs\n").unwrap();
    fs::write(tool.with_extension("d"), "toolbin: main.rs\n").unwrap();
    let harness = json!({"name":"suite", "kind":["test"], "src_path":top.join("a/main.rs")});
    let program = json!({"name":"toolbin", "kind":["bin"], "src_path":top.join("tool/main.rs")});
    let a = json!({"id":"a-id", "name":"a", "manifest_path":top.join("a/Cargo.toml"), "targets":[harness]});
    let b = json!({"id":"b-id", "name":"b", "manifest_path":top.join("b/Cargo.toml"), "targets":[]});
    let owner = json!({"id":"tool-id", "name":"tool", "manifest_path":top.join("tool/Cargo.toml"), "targets":[program]});
    let metadata = |member: &str, packages: Vec<serde_json::Value>| json!({
        "target_directory":top.join("target"), "workspace_members":[member], "packages":packages,
        "resolve":{"nodes":[{"id":member,"deps":[]},{"id":"tool-id","deps":[]}]}
    });
    let a_meta = metadata("a-id", if row == 1 { vec![a.clone(), owner.clone()] } else { vec![a.clone()] });
    let b_meta = metadata("b-id", if matches!(row, 2 | 4) { vec![b, owner.clone()] } else { vec![b] });
    let tool_meta = metadata("tool-id", vec![owner]);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!(r#"echo "$*" >> calls
case "$*" in
  *"{}/a/Cargo.toml"*) echo '{a_meta}' ;;
  *"{}/b/Cargo.toml"*) echo '{b_meta}' ;;
  *"{}/tool/Cargo.toml"*) echo '{tool_meta}' ;;
  *) exit 1 ;;
esac"#, top.display(), top.display(), top.display()));
    let test_artifact = json!({"reason":"compiler-artifact", "package_id":"a-id", "profile":{"test":true},
        "manifest_path":top.join("a/Cargo.toml"), "target":harness, "executable":suite});
    let tool_artifact = json!({"reason":"compiler-artifact", "package_id":"tool-id", "profile":{"test":false},
        "manifest_path":top.join("tool/Cargo.toml"), "target":program, "executable":tool, "filenames":[tool]});
    let first = Traced { code: Some(0), output: test_artifact.to_string(), ..Default::default() };
    let second = Traced { code: Some(0), output: tool_artifact.to_string(), ..Default::default() };
    let pass = Traced { code: Some(0), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed\n".into(),
        reads: [tool.clone()].into(), ..Default::default() };
    let roots = match row {
        1 => vec!["a".into()],
        4 => vec!["a".into(), "c".into(), "b".into()],
        _ => vec!["a".into(), "b".into()],
    };
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots, program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let store = Memory::default();
    store.learn_program("r:a/test/suite::one", "tool/bin/toolbin").unwrap();
    let replies = command_fixture::cached(&store, &first, &second, |_| {
        if row == 3 { vec![first.clone(), pass.clone()] } else { vec![first.clone(), second.clone(), pass.clone()] }
    });
    let tracer = tracer_fake::Fake::new(replies);
    let tracked = ["a/Cargo.toml", "a/main.rs", "b/Cargo.toml", "b/main.rs", "tool/Cargo.toml", "tool/main.rs", "hidden"].map(String::from).into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &tracked, events: None, tools: None };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    runner.prebuild_selected(&[(case.clone(), Vec::new())], 1).unwrap();
    let mut calls: Vec<String> = fs::read_to_string(top.join("calls")).unwrap_or_default().lines().map(str::to_owned).collect();
    calls.extend(tracer.calls.lock().unwrap().iter().filter(|call| call.program == top.join("cargo").to_string_lossy()).map(|call| call.args.join(" ")));
    let forbidden = format!("--manifest-path {}", top.join("tool/Cargo.toml").display());
    assert!(calls.iter().all(|line| !line.contains(&forbidden)), "{calls:?}");
    if row == 3 {
        assert!(calls.iter().all(|line| !line.contains("tool-id")), "{calls:?}");
        let run = runner.run(&case).unwrap();
        assert_eq!(run.outcome, "pass");
        let calls = fs::read_to_string(top.join("calls")).unwrap_or_default();
        let traced = tracer.calls.lock().unwrap();
        assert!(calls.lines().chain(traced.iter().filter(|call| call.program == top.join("cargo").to_string_lossy()).map(|call| call.args.join(" ")).collect::<Vec<_>>().iter().map(String::as_str))
            .all(|line| !line.contains(&forbidden) && !line.contains("tool-id")), "{calls}\n{traced:?}");
        runner.finish_builds();
        let notes = runner.notes();
        assert_eq!(notes.iter().filter(|line| line.contains("tool") && line.contains("inputs not known")).count(), 1, "{notes:?}");
        let owner = "tool/bin/toolbin (inputs not known): results cover every tracked file for r:a/test/suite::one; no listed Cargo workspace holds tool (rule 11.5).";
        assert!(notes.iter().any(|line| line == owner), "the owner note names the test that starts its program: {notes:?}");
        for file in &tracked {
            assert!(run.rows.iter().chain(run.group.iter().flat_map(|group| group.2.iter())).any(|r| r.kind == WT && &r.name == file), "{file}: {run:?}");
        }
    } else {
        let workspace = if row == 1 { "a" } else { "b" };
        let expected = format!("build --profile test --keep-going --message-format=json --manifest-path {} -p tool-id --bins", top.join(workspace).join("Cargo.toml").display());
        assert!(calls.contains(&expected), "expected {expected}; got {calls:?}");
    }
}

macro_rules! prebuild_cases {
    ($($name:ident: $row:expr),+ $(,)?) => { $(#[test] fn $name() { prebuild_not_in_root($row); })+ };
}

prebuild_cases! {
    path_dependency_in_case_workspace: 1,
    path_dependency_in_other_workspace: 2,
    owner_absent_from_listed_workspaces: 3,
    failing_root_before_the_holder: 4,
}
