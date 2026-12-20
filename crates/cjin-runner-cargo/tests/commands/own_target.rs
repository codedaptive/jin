use super::*;
use cjin_runner::RunError;
use cjin_tracer::{Process, Traced};
use store_memory::Memory;

#[test]
fn own_target_program_is_built_from_in_the_kept_failure() {
    own_target_failure(false);
}

#[test]
fn written_own_target_program_is_not_learned_or_refused() {
    own_target_failure(true);
}

fn own_target_failure(written: bool) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("a/src")).unwrap();
    fs::create_dir_all(top.join("tools/helper/src")).unwrap();
    fs::create_dir_all(top.join("docs")).unwrap();
    fs::write(top.join("docs/guide.txt"), "tracked outside both packages").unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['a', 'tools/helper']\n").unwrap();
    fs::write(top.join("a/Cargo.toml"), "[package]\nname='a'\nversion='0.1.0'\n").unwrap();
    fs::write(top.join("a/src/lib.rs"), "test source").unwrap();
    fs::write(top.join("tools/helper/Cargo.toml"), "[package]\nname='helper'\nversion='0.1.0'\n").unwrap();
    fs::write(top.join("tools/helper/src/main.rs"), "helper source").unwrap();
    let held = work_folder(&dir, &top, "");
    fs::create_dir_all(held.join("debug")).unwrap();
    let suite = held.join("debug/suite-a");
    fs::write(&suite, "built").unwrap();
    fs::write(suite.with_extension("d"), "suite-a: a/src/lib.rs\n").unwrap();
    let own_target = dir.join("home/cargo-target");
    let helper = own_target.join("debug/helper");
    fs::create_dir_all(helper.parent().unwrap()).unwrap();
    fs::write(&helper, "built helper").unwrap();
    let harness = json!({"name":"suite", "kind":["test"], "src_path":top.join("a/src/lib.rs")});
    let program = json!({"name":"helper", "kind":["bin"], "src_path":top.join("tools/helper/src/main.rs")});
    let a = json!({"id":"a-id", "name":"a", "manifest_path":top.join("a/Cargo.toml"), "targets":[harness]});
    let helper_package = json!({"id":"helper-id", "name":"helper", "manifest_path":top.join("tools/helper/Cargo.toml"), "targets":[program]});
    let metadata = json!({"target_directory":own_target, "workspace_members":["a-id", "helper-id"],
        "packages":[a, helper_package], "resolve":{"nodes":[{"id":"a-id","deps":[]},{"id":"helper-id","deps":[]}]}});
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!(r#"case "$1" in
  metadata) echo '{metadata}' ;;
  *) exit 1 ;;
esac"#));
    let artifact = json!({"reason":"compiler-artifact", "package_id":"a-id", "profile":{"test":true},
        "manifest_path":top.join("a/Cargo.toml"), "target":harness, "executable":suite});
    let build = Traced { code: Some(0), output: artifact.to_string(), ..Default::default() };
    let fail = Traced { code: Some(101), output: "test one ... FAILED\nfailures:\n    one\ntest result: FAILED. 0 passed; 1 failed\n".into(),
        reads: [helper.clone()].into(),
        writes: if written { [helper.clone()].into() } else { Default::default() },
        processes: [(2, Process { parent: 1, image: helper, paths: Default::default() })].into(),
        ..Default::default() };
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let store = Memory::default();
    let broken = Traced { code: Some(101), output: String::new(), ..Default::default() };
    let replies = command_fixture::cached(&store, &build, &build, |_| vec![build.clone(), fail, broken.clone(), broken.clone(), broken]);
    let tracer = tracer_fake::Fake::new(replies);
    let tracked = ["Cargo.toml", "a/Cargo.toml", "a/src/lib.rs", "tools/helper/Cargo.toml", "tools/helper/src/main.rs", "docs/guide.txt"].map(String::from).into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &tracked, events: None, tools: None };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    runner.prebuild_selected(&[(case.clone(), Vec::new())], 1).unwrap();
    let result = runner.run(&case);
    if written {
        assert!(!matches!(&result, Err(RunError::Pending { message, .. }) if message.contains("did not attribute")),
            "written own target was refused: {result:?}");
        assert!(result.is_ok(), "written own target should not be learned or refused: {result:?}");
        assert_eq!(result.unwrap().outcome, "fail", "written own target");
        let notes = runner.notes();
        assert!(!notes.iter().any(|note| note.contains("tools/helper/bin/helper")), "written own target was learned: {notes:?}");
        return;
    }
    assert!(matches!(&result, Err(RunError::Partial(_))), "unwritten own target: expected Partial with a kept failure, got {result:?}");
    let Err(RunError::Partial(kept)) = result else { unreachable!() };
    assert_eq!(kept.len(), 1, "unwritten own target");
    let run = kept[0].as_ref().unwrap();
    assert_eq!(run.outcome, "fail", "unwritten own target");
    let expected = evaluator.now(WT, "docs/guide.txt");
    assert!(run.group.as_ref().unwrap().2.iter().any(|row| row.kind == expected.kind && row.name == expected.name),
        "unwritten own target: missing outside-package tracked file: {run:?}");
    let notes = runner.notes();
    assert!(notes.iter().any(|note| note == "tools/helper/bin/helper (inputs not known): results cover every tracked file for r:a/test/suite::one"),
        "unwritten own target: {notes:?}");
}
