// codechi:test zit
use super::*;
use cjin_cases::ToolFault;

fn assert_left_out(met: cjin_runner::MetFault) -> String {
    assert_eq!(met.fault, ToolFault::new("left-out", "prove in a folder that holds it: w/b/Cargo.toml"));
    assert_eq!(met.cause, "this folder leaves out a member manifest of the Cargo workspace, so the workspace is left out");
    met.fault.error(&met.cause)
}

fn left_out_workspace(root_discovery: bool) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("w/a")).unwrap();
    fs::write(top.join("w/Cargo.toml"), "[workspace]\nmembers=['a','b']\n").unwrap();
    fs::write(top.join("w/a/Cargo.toml"), "[package]\nname='a'\nversion='0.1.0'\n").unwrap();
    script(&top.join("rustc"), "echo 'host: test-target'");
    let text = format!("error: failed to load manifest for workspace member `{}`\nreferenced by workspace at `{}`\n\nCaused by:\n  failed to read `{}`\n\nCaused by:\n  No such file or directory (os error 2)",
        top.join("w/b").display(), top.join("w/Cargo.toml").display(), top.join("w/b/Cargo.toml").display());
    script(&top.join("cargo"), &format!("[[ $1 == metadata ]]\nprintf '%s\\n' '{text}' >&2\nexit 101"));
    tracer_fake::settle(&dir, None);
    let error = if root_discovery {
        let result = cjin_runner_cargo::package_roots(&top, &["w".into()]);
        let Err(cjin_runner::RunFault::Failed(message)) = result else { panic!("{result:?}") };
        message
    } else {
        let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["w/a".into()], program: None };
        let evaluator = Evaluator::new(&top).set_up().unwrap();
        let ctx = Execution {
            config: &JinConfig { runners: vec![config.clone()], ..Default::default() }, evaluator: &evaluator,
            state: &dir, tracer: &tracer_fake::Fake::new([]), tracked: &Default::default(), events: None, tools: None,
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        let runner = Cargo::new(ctx);
        runner.prebuild_cargo(&["w/a".into()]);
        let result = runner.list(&config, "w/a");
        let Err(cjin_runner::ListingError::Pending { message, faults, stop: None, unkept: None, .. }) = result
            else { panic!("{:?}", result.err()) };
        let [met]: [_; 1] = faults.try_into().unwrap();
        assert_eq!(message, met.cause);
        assert_left_out(met)
    };
    let fault = ToolFault::from_text(&error).expect(&error);
    assert_eq!(fault.reason, "left-out", "{error}");
    assert_eq!(fault.slower_path, "prove in a folder that holds it: w/b/Cargo.toml", "{error}");
    assert!(error.contains("w/b/Cargo.toml"), "{error}");
    assert!(!error.contains("tool-failed"), "{error}");
}

macro_rules! rows {
    ($($name:ident: $root_discovery:expr),+ $(,)?) => {
        $(#[test] fn $name() { left_out_workspace($root_discovery); })+
    };
}

rows! {
    listed_package: false,
    listed_workspace: true,
}

fn later_failure(build: bool, traced: bool) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("w/a")).unwrap();
    fs::write(top.join("w/Cargo.toml"), "[workspace]\nmembers=['a','b']\n").unwrap();
    fs::write(top.join("w/a/Cargo.toml"), "[package]\nname='a'\nversion='0.1.0'\n").unwrap();
    let metadata = json!({"workspace_root":top.join("w"), "target_directory":top.join("target"),
        "workspace_members":["a"], "packages":[{"id":"a", "name":"a",
        "manifest_path":top.join("w/a/Cargo.toml"), "targets":[]}], "resolve":{"nodes":[]}});
    let error = format!("error: failed to load manifest for workspace member `{}`\nreferenced by workspace at `{}`\n\nCaused by:\n  failed to read `{}`\n\nCaused by:\n  No such file or directory (os error 2)",
        top.join("w/b").display(), top.join("w/Cargo.toml").display(), top.join("w/b/Cargo.toml").display());
    script(&top.join("rustc"), "echo 'host: test-target'");
    let failed_call = if build { "build" } else { "metadata-full" };
    script(&top.join("cargo"), &format!(r#"echo "$*" >> calls
case "$*" in
  *" --no-deps "*) echo '{metadata}' ;;
  metadata*) if [[ '{failed_call}' == metadata-full ]]; then printf '%s\n' '{error}' >&2; exit 101; fi; echo '{metadata}' ;;
  'build --profile test'*) printf '%s\n' '{error}' >&2; exit 101 ;;
  *) exit 1 ;;
esac"#));
    tracer_fake::settle(&dir, None);
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["w/a".into()], program: None };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let tracer = tracer_fake::Fake::new([cjin_tracer::Traced { code: Some(101), output: error, ..Default::default() }]);
    let store = store_memory::Memory::default();
    let ctx = Execution {
        config: &JinConfig { runners: vec![config.clone()], ..Default::default() }, evaluator: &evaluator,
        state: &dir, tracer: &tracer, tracked: &Default::default(), events: None, tools: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let runner = Cargo::new(ctx);
    let runner = if traced { runner.with_build_reads(&store) } else { runner };
    let error = if build {
        runner.prebuild_cargo(&["w/a".into()]);
        let result = runner.list(&config, "w/a");
        let Err(cjin_runner::ListingError::Pending { message, faults, stop: None, unkept: None, .. }) = result
            else { panic!("{:?}", result.err()) };
        let [met]: [_; 1] = faults.try_into().unwrap();
        assert_eq!(message, met.cause);
        assert_left_out(met)
    } else {
        let result = runner.workspace_meta("w/a");
        let Err(cjin_runner::StepFault::Tool(met)) = result else { panic!("{result:?}") };
        assert_left_out(met)
    };
    let calls = fs::read_to_string(top.join("calls")).unwrap();
    assert!(calls.lines().any(|line| line.contains("--no-deps")), "{calls}");
    if traced {
        assert!(tracer.calls.lock().unwrap().iter().any(|call| call.args.starts_with(&["build".into(), "--profile".into(), "test".into()])));
    } else {
        assert!(calls.lines().any(|line| if build { line.starts_with("build --profile test") } else { line.contains("--filter-platform") }), "{calls}");
    }
    assert_eq!(ToolFault::from_text(&error), Some(ToolFault::new("left-out", "prove in a folder that holds it: w/b/Cargo.toml")), "{error}");
    assert!(!error.contains("tool-failed") && !error.contains("Cargo build failed"), "{error}");
}

macro_rules! later_rows {
    ($($name:ident: ($build:expr, $traced:expr)),+ $(,)?) => {
        $(#[test] fn $name() { later_failure($build, $traced); })+
    };
}

later_rows! {
    full_metadata_left_out: (false, false),
    build_left_out: (true, false),
    traced_build_left_out: (true, true),
}

fn doctest_left_out(fallback: bool) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("w/a/src")).unwrap();
    fs::write(top.join("w/Cargo.toml"), "[workspace]\nmembers=['a','b']\n").unwrap();
    fs::write(top.join("w/a/Cargo.toml"), "[package]\nname='a'\nversion='0.1.0'\n").unwrap();
    fs::write(top.join("w/a/src/lib.rs"), "").unwrap();
    let metadata = json!({"workspace_root":top.join("w"), "target_directory":top.join("target"),
        "workspace_members":["a"], "packages":[{"id":"a", "name":"a",
        "manifest_path":top.join("w/a/Cargo.toml"),
        "targets":[{"name":"a", "kind":["lib"], "src_path":top.join("w/a/src/lib.rs")}]}],
        "resolve":{"nodes":[{"id":"a", "deps":[]}]}});
    let error = format!("error: failed to load manifest for workspace member `{}`", top.join("w/b").display());
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!(r#"echo "$*" >> calls
case "$*" in
  metadata*) echo '{metadata}' ;;
  'build --profile test'*) exit 0 ;;
  'test --doc --no-fail-fast'*) if [[ '{fallback}' == false ]]; then printf '%s\n' '{error}' >&2; fi; exit 101 ;;
  'test --doc --manifest-path'*) printf '%s\n' '{error}' >&2; exit 101 ;;
  *) exit 1 ;;
esac"#));
    tracer_fake::settle(&dir, None);
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["w/a".into()], program: None };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let ctx = Execution {
        config: &JinConfig { runners: vec![config.clone()], ..Default::default() }, evaluator: &evaluator,
        state: &dir, tracer: &tracer_fake::Fake::new([]), tracked: &Default::default(), events: None, tools: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let runner = Cargo::new(ctx);
    runner.prebuild_cargo(&["w/a".into()]);
    let result = runner.list(&config, "w/a");
    let error = match result {
        Err(cjin_runner::ListingError::Pending { message, faults, stop: None, unkept: None, .. }) => {
            let [met]: [_; 1] = faults.try_into().unwrap();
            assert_eq!(message, met.cause);
            assert_left_out(met)
        }
        other => panic!("{:?}", other.err()),
    };
    let calls = fs::read_to_string(top.join("calls")).unwrap();
    assert!(calls.lines().any(|line| line.starts_with("test --doc --no-fail-fast")), "{calls}");
    assert_eq!(calls.lines().any(|line| line.starts_with("test --doc --manifest-path")), fallback, "{calls}");
    assert_eq!(ToolFault::from_text(&error), Some(ToolFault::new("left-out", "prove in a folder that holds it: w/b/Cargo.toml")), "{error}");
}

macro_rules! doctest_rows {
    ($($name:ident: $fallback:expr),+ $(,)?) => {
        $(#[test] fn $name() { doctest_left_out($fallback); })+
    };
}

doctest_rows! {
    doctest_listing_left_out: false,
    doctest_fallback_left_out: true,
}
