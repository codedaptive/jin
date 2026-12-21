// codechi:test rit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::{RowSource, OUT, WT};
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use serde_json::json;
use std::time::{Duration, Instant};
use std::{fs, path::Path};

#[path = "commands/command_fixture.rs"]
mod command_fixture;
#[path = "commands/mixed.rs"]
mod mixed;
#[path = "commands/lock_stale.rs"]
mod lock_stale;
#[path = "commands/prebuild_not_in_root.rs"]
mod prebuild_not_in_root;
#[path = "commands/unknown_program.rs"]
mod unknown_program;
#[path = "commands/own_target.rs"]
mod own_target;
use command_fixture::{fixture, fixture_top, script, work_folder};

#[path = "commands/artifacts.rs"]
mod artifacts;
#[path = "commands/build_inputs.rs"]
mod build_inputs;
#[path = "commands/build_output_missing.rs"]
mod build_output_missing;
#[path = "commands/dep_info_gone.rs"]
mod dep_info_gone;
#[path = "commands/program_dep_info_gone.rs"]
mod program_dep_info_gone;
#[path = "commands/first_seen_dep_info_gone.rs"]
mod first_seen_dep_info_gone;
#[path = "commands/rebuild.rs"]
mod rebuild;
#[path = "commands/trace_gap.rs"] mod trace_gap;
#[path = "commands/libraries.rs"]
mod libraries;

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
    let tracked = ["a/src/lib.rs".into(), "a/src/checks.rs".into(), "a/guide.md".into()].into();
    let ctx = Execution {
        config: &config,
        evaluator: &evaluator,
        state: &dir,
        tracer: &tracer,
        tracked: &tracked,
        events: None,
    };
    let runner = Cargo::new(ctx);
    runner.prebuild_cargo(&["a".into()], Instant::now() + Duration::from_secs(3600));
    let found = runner.list(&crate::listing_call(&config.runners[0], "a")).unwrap();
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
    assert_eq!(&traced[1].args[4..], ["-p", "a", "--", "1)", "--skip=11)"]);
    let checks = evaluator.now(WT, "a/src/checks.rs");
    let guide = evaluator.now(WT, "a/guide.md");
    assert!(!unit.rows.contains(&checks) && !unit.rows.contains(&guide), "what the test is built from is among what it read (ruling 69)");
    let (name, _, built) = unit.group.clone().unwrap();
    assert!(name.starts_with(cjin_rows::BUILT) && built.contains(&checks) && !built.contains(&guide), "{name}: {built:?}");
    let members = doc.group.unwrap().2;
    assert!(members.contains(&guide) && !members.contains(&checks));
    runner.prebuild_cargo(&["b".into()], Instant::now() + Duration::from_secs(3600));
    let calls = fs::read_to_string(top.join("calls")).unwrap();
    let path = top.join("Cargo.toml");
    let path = path.display();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        [
            format!("metadata --format-version 1 --filter-platform test-target --manifest-path {path}"),
            format!("build --profile test --tests --bins --examples --keep-going --message-format=json --manifest-path {path} -p a"),
            format!("test --doc --message-format=json --manifest-path {} -p a -- --list --format terse", manifest.display()),
            format!("build --profile test --tests --bins --examples --keep-going --message-format=json --manifest-path {path} -p b"),
        ]
    );
}

fn listing_call<'a>(runner: &'a cjin_cases::RunnerConfig, root: &'a str) -> cjin_runner::ListingCall<'a> {
    cjin_runner::ListingCall {
        runner,
        root,
        end: std::time::Instant::now() + std::time::Duration::from_secs(3600),
    }
}
