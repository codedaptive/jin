// codechi:test rit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::{RowSource, OUT, WT};
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use serde_json::json;
use std::{fs, path::Path};

#[path = "commands/command_fixture.rs"]
mod command_fixture;
#[path = "commands/mixed.rs"]
mod mixed;
use command_fixture::{fixture, fixture_top, script, work_folder};

#[path = "commands/artifacts.rs"]
mod artifacts;
#[path = "commands/build_inputs.rs"]
mod build_inputs;
#[path = "commands/dep_info_gone.rs"]
mod dep_info_gone;
#[path = "commands/program_dep_info_gone.rs"]
mod program_dep_info_gone;
#[path = "commands/first_seen_dep_info_gone.rs"]
mod first_seen_dep_info_gone;
#[path = "commands/rebuild.rs"]
mod rebuild;
#[path = "commands/libraries.rs"]
mod libraries;

#[test]
fn declared_outside_harness_input_removed_during_build_is_pending() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("a/src")).unwrap();
    fs::create_dir_all(top.join("target")).unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\n").unwrap();
    fs::write(top.join("a/src/lib.rs"), "library").unwrap();
    fs::create_dir(dir.join("inputs")).unwrap();
    std::os::unix::fs::symlink(dir.join("inputs"), dir.join("alias")).unwrap();
    let outside = dir.join("inputs").canonicalize().unwrap().join("outside.rs");
    let alias = dir.join("alias/outside.rs");
    let binary = top.join("suite");
    let manifest = top.join("a/Cargo.toml");
    let target = json!({"name":"sample","kind":["lib"]});
    let metadata = json!({"target_directory":top.join("target"),"packages":[
        {"id":"a","name":"alpha","manifest_path":manifest,"targets":[target]}
    ],"resolve":{"nodes":[{"id":"a","deps":[]}]}});
    let library = json!({"reason":"compiler-artifact","profile":{"test":false},
        "manifest_path":manifest,"target":target,"filenames":[top.join("libsample-abc.rlib")]});
    let artifact = json!({"reason":"compiler-artifact","profile":{"test":true},
        "manifest_path":manifest,"target":target,"executable":binary});
    fs::write(top.join("sample-abc.d"), "libsample-abc.rlib: a/src/lib.rs\n").unwrap();
    script(&top.join("rustc"), "[[ \"$*\" == '-vV' ]]\necho 'host: test-target'");
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..Default::default()
    };
    for (dep, remove, state) in [(&outside, false, "unchanged"), (&outside, true, "removed"), (&alias, true, "alias-removed")] {
        fs::write(&outside, "outside").unwrap();
        script(&binary, "echo 'test one ... ok'");
        fs::write(binary.with_extension("d"), format!("suite: a/src/lib.rs {}\n", dep.display())).unwrap();
        script(&top.join("cargo"), &format!(
            "case \"$1 $2\" in\n  \"metadata --format-version\") echo '{metadata}' ;;\n  \"build --profile\") {}; echo '{library}'; echo '{artifact}' ;;\n  *) exit 1 ;;\nesac",
            if remove { format!("/bin/rm -f '{}'", outside.display()) } else { ":".into() },
        ));
        let evaluator = Evaluator::new(&top).with_outside(&[outside.to_string_lossy().into_owned()]);
        let tracer = cjin_tracer_procio::Procio;
        let tracked = ["a/src/lib.rs".into()].into();
        let state = dir.join(state);
        fs::create_dir_all(&state).unwrap();
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None, tools: None };
        let runner = Cargo::new(ctx, ctx.tracked);
        let case = TestCase::parse("r:a/unit/sample::one", &config.runners[0]).unwrap();
        let result = runner.run(&case);
        if remove {
            assert!(matches!(result, Err(cjin_runner::RunError::Pending { tree_changed: true, .. })), "{dep:?}: {result:?}");
        } else {
            assert!(result.is_ok(), "{result:?}");
        }
    }
}

#[test]
fn each_root_selection_builds_its_own_packages_and_never_the_workspace() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("a/src")).unwrap();
    fs::create_dir_all(top.join("target")).unwrap();
    fs::create_dir_all(top.join("b")).unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\n").unwrap();
    fs::write(top.join("a/src/lib.rs"), "library").unwrap();
    fs::write(top.join("a/src/checks.rs"), "tests").unwrap();
    fs::write(top.join("a/guide.md"), "normal library").unwrap();
    fs::write(top.join("sample-abc.d"), "libsample-abc.rlib: a/src/lib.rs a/guide.md\n").unwrap();
    let outside = dir.join("local source.rs");
    fs::write(&outside, "outside").unwrap();
    let binary = top.join("suite");
    let manifest = top.join("a/Cargo.toml");
    let target = json!({"name":"sample","kind":["lib"]});
    let metadata = json!({"target_directory":top.join("target"),"packages":[
        {"id":"a","name":"alpha","manifest_path":manifest,"targets":[target]},
        {"id":"b","name":"beta","manifest_path":top.join("b/Cargo.toml"),"targets":[]}
    ],"resolve":{"nodes":[{"id":"a","deps":[]}]}});
    let library = json!({"reason":"compiler-artifact","profile":{"test":false},
        "manifest_path":manifest,"target":target,"filenames":[top.join("libsample-abc.rlib")]});
    let artifact = json!({"reason":"compiler-artifact","profile":{"test":true},
        "manifest_path":manifest,"target":target,"executable":binary});
    script(
        &top.join("rustc"),
        r#"[[ "$*" == '-vV' ]]
echo 'host: test-target'"#,
    );
    script(
        &top.join("cargo"),
        &format!(
            r#"
echo "$*" >> calls
case "$1 $2" in
  "metadata --format-version") echo '{metadata}' ;;
  "build --profile") echo '{library}'; echo '{artifact}' ;;
  "test --doc") echo '  Doc-tests sample' >&2; echo 'src/lib.rs - (line 1): test'; echo 'src/lib.rs - (line 11): test' ;;
  *) exit 1 ;;
esac"#
        ),
    );
    script(
        &binary,
        r#"case "$*" in
  "--list --format terse") printf 'one: test\nskipped: test\nother: benchmark\n' ;;
  "--list --ignored --format terse") echo 'skipped: test' ;;
  *) exit 1 ;;
esac"#,
    );
    fs::write(binary.with_extension("d"), "suite.d: ignore\nsuite: a/src/lib.rs a/src/checks.rs ../local\\ source.rs ../missing\n").unwrap();
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top).with_outside(&[outside.to_string_lossy().into_owned()]);
    let tracer = tracer_fake::Fake::new([Default::default(), Default::default()]);
    let visible = ["a/src/lib.rs".into(), "a/src/checks.rs".into(), "a/guide.md".into()].into();
    let ctx = Execution {
        config: &config,
        evaluator: &evaluator,
        state: &dir,
        tracer: &tracer,
        tracked: &visible,
        events: None,
        tools: None,
    };
    let runner = Cargo::new(ctx, ctx.tracked);
    runner.prebuild_cargo(&["a".into()]);
    let found = runner.list(&config.runners[0], "a").unwrap();
    assert_eq!(found.tests, ["r:a/unit/sample::one", "r:a/doc/lib::src/lib.rs - (line 1)", "r:a/doc/lib::src/lib.rs - (line 11)"]);
    assert_eq!(found.ignored, ["r:a/unit/sample::skipped"]);
    assert!(found.rows.contains(&evaluator.now(WT, "a/src/lib.rs")));
    let external: Vec<_> = found.rows.iter().filter(|r| r.kind == OUT).cloned().collect();
    assert_eq!(external, [evaluator.now(OUT, outside.to_str().unwrap())]);
    let hash = cjin_rows::blob_id(&fs::read(&binary).unwrap());
    let staged = dir.join(format!("bin/suite-{}.partial", &hash[..16]));
    fs::create_dir_all(&staged).unwrap();
    let run = |index: usize| runner.run(&TestCase::parse(&found.tests[index], &config.runners[0]).unwrap()).unwrap();
    let unit = run(0);
    assert!(staged.is_dir(), "another writer's staging path was disturbed");
    let doc = run(1);
    let traced = tracer.calls.lock().unwrap();
    assert_eq!(&traced[1].args[5..], ["1)", "--skip=11)"]);
    let checks = evaluator.now(WT, "a/src/checks.rs");
    let guide = evaluator.now(WT, "a/guide.md");
    assert!(!unit.rows.contains(&checks) && !unit.rows.contains(&guide), "what the test is built from is among what it read (ruling 69)");
    let (name, _, built) = unit.group.clone().unwrap();
    assert!(name.starts_with(cjin_rows::BUILT) && built.contains(&checks) && !built.contains(&guide), "{name}: {built:?}");
    let members = doc.group.unwrap().2;
    assert!(members.contains(&guide) && !members.contains(&checks));
    runner.prebuild_cargo(&["b".into()]);
    let calls = fs::read_to_string(top.join("calls")).unwrap();
    let path = top.join("Cargo.toml");
    let path = path.display();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        [
            format!("metadata --format-version 1 --filter-platform test-target --manifest-path {path}"),
            format!("build --profile test --tests --bins --examples --keep-going --message-format=json --manifest-path {path} -p a"),
            format!("test --doc --no-fail-fast --manifest-path {path} -p alpha -- --list --format terse"),
            format!("build --profile test --tests --bins --examples --keep-going --message-format=json --manifest-path {path} -p b"),
        ]
    );
}
