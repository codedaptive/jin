use super::*;
use cjin_cases::ToolFault;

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
    let error = if root_discovery {
        cjin_runner_cargo::package_roots(&top, &["w".into()]).unwrap_err()
    } else {
        let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["w/a".into()], program: None };
        let evaluator = Evaluator::new(&top);
        let ctx = Execution {
            config: &JinConfig { runners: vec![config.clone()], ..Default::default() }, evaluator: &evaluator,
            state: &dir, tracer: &tracer_fake::Fake::new([]), tracked: &Default::default(), events: None, tools: None,
        };
        let runner = Cargo::new(ctx);
        runner.prebuild_cargo(&["w/a".into()]);
        let result = runner.list(&config, "w/a");
        let Err(cjin_runner::ListingError::Fatal(message)) = result else { panic!("{:?}", result.err()) };
        message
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

fn later_failure(build: bool) {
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
    let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["w/a".into()], program: None };
    let evaluator = Evaluator::new(&top);
    let ctx = Execution {
        config: &JinConfig { runners: vec![config.clone()], ..Default::default() }, evaluator: &evaluator,
        state: &dir, tracer: &tracer_fake::Fake::new([]), tracked: &Default::default(), events: None, tools: None,
    };
    let runner = Cargo::new(ctx);
    let error = if build {
        runner.prebuild_cargo(&["w/a".into()]);
        let result = runner.list(&config, "w/a");
        let Err(cjin_runner::ListingError::Fatal(message)) = result else { panic!("{:?}", result.err()) };
        message
    } else {
        runner.workspace_meta("w/a").unwrap_err()
    };
    let calls = fs::read_to_string(top.join("calls")).unwrap();
    assert!(calls.lines().any(|line| line.contains("--no-deps")), "{calls}");
    assert!(calls.lines().any(|line| if build { line.starts_with("build --profile test") } else { line.contains("--filter-platform") }), "{calls}");
    assert_eq!(ToolFault::from_text(&error), Some(ToolFault::new("left-out", "prove in a folder that holds it: w/b/Cargo.toml")), "{error}");
    assert!(!error.contains("tool-failed") && !error.contains("Cargo build failed"), "{error}");
}

macro_rules! later_rows {
    ($($name:ident: $build:expr),+ $(,)?) => {
        $(#[test] fn $name() { later_failure($build); })+
    };
}

later_rows! {
    full_metadata_left_out: false,
    build_left_out: true,
}
