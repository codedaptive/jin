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
#[path = "commands/no_clear_result.rs"]
mod no_clear_result;
use command_fixture::{fixture, fixture_top, script, template, BuildTracer};

#[path = "commands/started_program.rs"] mod started_program;
#[path = "commands/nothing_tells.rs"] mod nothing_tells;
#[path = "commands/listed_workspace.rs"] mod listed_workspace;
#[path = "commands/left_out_member.rs"] mod left_out_member;
#[path = "commands/unlisted_member.rs"] mod unlisted_member;
#[path = "commands/workspace_roots.rs"] mod workspace_roots;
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
fn host_probe_start_fault() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("a")).unwrap();
    script(&top.join("cargo"), "echo '{}'");
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let ctx = Execution {
        config: &JinConfig::default(), evaluator: &evaluator, state: &dir,
        tracer: &tracer_fake::Fake::new([]), tracked: &Default::default(), events: None, tools: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let result = Cargo::new(ctx).workspace_meta("a");
    let Err(cjin_runner::StepFault::Tool(met)) = result else { panic!("{result:?}") };
    assert_eq!(met.cause, "rustc: rustc -vV: not installed");
    assert_eq!(met.fault, cjin_cases::ToolFault::new("tool-missing", "rustc installed, then the same command"));
}

#[test]
fn host_probe_answer_fault() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("a")).unwrap();
    script(&top.join("cargo"), "echo '{}'");
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let ctx = Execution {
        config: &JinConfig::default(), evaluator: &evaluator, state: &dir,
        tracer: &tracer_fake::Fake::new([]), tracked: &Default::default(), events: None, tools: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    for (body, expected) in [
        ("echo 'error: broken' >&2; exit 3",
         "rustc: rustc -vV: a: exited with 3: error: broken"),
        ("echo 'release: 1.0'",
         "rustc: rustc -vV: printed no host: line"),
    ] {
        script(&top.join("rustc"), body);
        let result = Cargo::new(ctx).workspace_meta("a");
        let Err(cjin_runner::StepFault::Tool(met)) = result else { panic!("{result:?}") };
        assert_eq!(met.cause, expected, "{body}");
        assert_eq!(met.fault, cjin_cases::ToolFault::new("tool-failed", "rustc -vV run by hand until it answers, then the same command"));
    }
}

#[test]
fn cargo_metadata_fault() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(&top).unwrap();
    script(&top.join("rustc"), "echo 'host: x86_64-unknown-linux-gnu'");
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let ctx = Execution {
        config: &JinConfig::default(), evaluator: &evaluator, state: &dir,
        tracer: &tracer_fake::Fake::new([]), tracked: &Default::default(), events: None, tools: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let command = format!("cargo metadata --format-version 1 --no-deps --manifest-path {} --locked", top.join("a/Cargo.toml").display());
    for (body, reason) in [
        ("echo 'details' >&2; echo 'error: broken' >&2; exit 3", None),
        ("echo '!'", Some("internal")),
    ] {
        script(&top.join("cargo"), &format!("[[ $1 == metadata ]]\n{body}"));
        let result = Cargo::new(ctx).workspace_meta("a");
        match (reason, result.unwrap_err()) {
            (None, cjin_runner::StepFault::Run(cjin_runner::RunFault::Failed(text))) => {
                assert!(text.starts_with("1:"), "{body}: {text}");
                assert!(text.contains(&command), "{body}: {text}");
                assert!(text.contains("error: broken"), "{body}: {text}");
                assert!(text.contains("details"), "{body}: {text}");
                assert!(cjin_cases::ToolFault::from_text(&text).is_none(), "{body}: {text}");
            }
            (Some(reason), cjin_runner::StepFault::Tool(met)) => {
                assert_eq!(met.fault, cjin_cases::ToolFault::new(reason, "the tests run by their own tool, without Jin"));
                assert_eq!(met.cause, format!("cargo: {command}: expected value at line 1 column 1"));
            }
            other => panic!("{body}: {other:?}"),
        }
    }
}

#[test]
fn cargo_build_start_fault() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("a")).unwrap();
    fs::create_dir_all(top.join("target")).unwrap();
    let manifest = top.join("a/Cargo.toml");
    let metadata = json!({"target_directory":top.join("target"),"packages":[{
        "id":"a","name":"alpha","manifest_path":manifest,"targets":[]
    }]});
    script(&top.join("rustc"), "echo 'host: test-target'");
    let cargo = top.join("cargo");
    script(&cargo, &format!("[[ $1 == metadata ]]\necho '{metadata}'\nif [[ \"$*\" == *--filter-platform* ]]; then /bin/chmod -x \"$0\"; fi"));
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let ctx = Execution {
        config: &JinConfig { runners: vec![config.clone()], ..Default::default() }, evaluator: &evaluator,
        state: &dir, tracer: &tracer_fake::Fake::new([]), tracked: &Default::default(), events: None, tools: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let runner = Cargo::new(ctx);
    tracer_fake::settle(&dir, None);
    runner.prebuild_cargo(&["a".into()]);
    let result = runner.list(&config, "a");
    let Err(cjin_runner::ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, tests }) = result
        else { panic!("{:?}", result.err()) };
    let [met]: [_; 1] = faults.try_into().unwrap();
    assert!(tests.is_empty());
    assert_eq!(message, met.cause);
    let cargo = cargo.display();
    let command = format!("{cargo} build --profile test --tests --bins --examples --keep-going --message-format=json --manifest-path {} -p a", manifest.display());
    assert_eq!(message, format!("{cargo}: {command}: Permission denied (os error 13)"));
    assert_eq!(met.fault, cjin_cases::ToolFault::new("tool-failed", format!("{command} run by hand until it answers, then the same command")));
}

#[test]
fn doctest_listing_start_fault() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("a")).unwrap();
    fs::create_dir_all(top.join("target")).unwrap();
    let metadata = json!({"target_directory":top.join("target"),"packages":[{
        "id":"a","name":"alpha","manifest_path":top.join("a/Cargo.toml"),
        "targets":[{"name":"sample","kind":["lib"]}]
    }],"resolve":{"nodes":[{"id":"a","deps":[]}]}});
    script(&top.join("rustc"), "echo 'host: test-target'");
    let cargo = top.join("cargo");
    script(&cargo, &format!(r#"case "$1" in
        metadata) echo '{metadata}' ;;
        build) /bin/chmod -x "$0" ;;
        *) exit 1 ;;
    esac"#));
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let ctx = Execution {
        config: &JinConfig { runners: vec![config.clone()], ..Default::default() }, evaluator: &evaluator,
        state: &dir, tracer: &tracer_fake::Fake::new([]), tracked: &Default::default(), events: None, tools: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let runner = Cargo::new(ctx);
    tracer_fake::settle(&dir, None);
    runner.prebuild_cargo(&["a".into()]);
    let result = runner.list(&config, "a");
    let Err(cjin_runner::ListingError::Pending { message, faults, stop: None, unkept: None, tracer_reason: None, tests }) = result
        else { panic!("{:?}", result.err()) };
    let [met]: [_; 1] = faults.try_into().unwrap();
    assert!(tests.is_empty());
    assert_eq!(message, met.cause);
    let cargo = cargo.display();
    let command = format!("{cargo} test --doc --no-fail-fast --manifest-path {} -p alpha -- --list --format terse", top.join("a/Cargo.toml").display());
    assert_eq!(message, format!("{cargo}: {command}: Permission denied (os error 13)"));
    assert_eq!(met.fault, cjin_cases::ToolFault::new("tool-failed", format!("{command} run by hand until it answers, then the same command")));
}

#[test]
fn each_root_selection_builds_its_own_packages_and_never_the_workspace() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("a/src")).unwrap();
    fs::create_dir_all(top.join("target")).unwrap();
    fs::create_dir_all(top.join("b")).unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\n").unwrap();
    fs::write(top.join("a/Cargo.toml"), "[package]\nname = 'alpha'\nversion = '0.1.0'\n").unwrap();
    fs::write(top.join("b/Cargo.toml"), "[package]\nname = 'beta'\nversion = '0.1.0'\n").unwrap();
    fs::write(top.join("a/src/lib.rs"), "library").unwrap();
    fs::write(top.join("a/src/checks.rs"), "tests").unwrap();
    fs::write(top.join("a/guide.md"), "normal library").unwrap();
    fs::write(top.join("sample-abc.d"), "libsample-abc.rlib: a/src/lib.rs a/guide.md\n").unwrap();
    let outside = dir.join("local source.rs");
    fs::write(&outside, "outside").unwrap();
    let binary = top.join("suite");
    let manifest = top.join("a/Cargo.toml");
    let target = json!({"name":"sample","kind":["lib"]});
    let metadata = json!({"workspace_root":top,"target_directory":top.join("target"),"packages":[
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
    tracer_fake::settle(&dir, None);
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
    let evaluator = Evaluator::new(&top).with_outside(&[outside.to_string_lossy().into_owned()], None).set_up().unwrap();
    let tracer = tracer_fake::Fake::new([Default::default(), Default::default()]);
    let tracked = ["a/src/lib.rs".into(), "a/src/checks.rs".into(), "a/guide.md".into()].into();
    let ctx = Execution {
        config: &config,
        evaluator: &evaluator,
        state: &dir,
        tracer: &tracer,
        tracked: &tracked,
        events: None,
        tools: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let runner = Cargo::new(ctx);
    tracer_fake::settle(&dir, None);
    runner.prebuild_cargo(&["a".into()]);
    let found = runner.list(&config.runners[0], "a").unwrap();
    assert_eq!(found.tests, ["r:a/unit/sample::one", "r:a/doc/lib::src/lib.rs - (line 1)", "r:a/doc/lib::src/lib.rs - (line 11)"]);
    assert_eq!(found.ignored, ["r:a/unit/sample::skipped"]);
    assert!(found.rows.contains(&evaluator.now(WT, "a/src/lib.rs")));
    let external: Vec<_> = found.rows.iter().filter(|r| r.kind == OUT).cloned().collect();
    assert_eq!(external, [evaluator.now(OUT, outside.to_str().unwrap())]);
    let hash = cjin_rows::blob_id(&fs::read(&binary).unwrap());
    let live = cjin_runner::RunFolder::make(&dir.join("staged"), "").unwrap();
    let staged = live.path().join(format!("suite-{}.partial", &hash[..16]));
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
    let a = top.join("a/Cargo.toml");
    let b = top.join("b/Cargo.toml");
    let a = a.display();
    let b = b.display();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        [
            format!("metadata --format-version 1 --no-deps --manifest-path {a} --locked"),
            format!("metadata --format-version 1 --filter-platform test-target --manifest-path {a}"),
            format!("build --profile test --tests --bins --examples --keep-going --message-format=json --manifest-path {a} -p a"),
            format!("test --doc --no-fail-fast --manifest-path {a} -p alpha -- --list --format terse"),
            format!("metadata --format-version 1 --no-deps --manifest-path {b} --locked"),
            format!("build --profile test --tests --bins --examples --keep-going --message-format=json --manifest-path {b} -p b"),
        ]
    );
}
