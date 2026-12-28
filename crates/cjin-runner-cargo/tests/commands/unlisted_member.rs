use super::*;
use cjin_cases::ToolFault;

#[test]
fn listed_package_its_workspace_does_not_list_is_a_failing_listing() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("w/a")).unwrap();
    fs::write(top.join("w/Cargo.toml"), "[workspace]\nmembers=['b']\n").unwrap();
    fs::write(top.join("w/a/Cargo.toml"), "[package]\nname='a'\nversion='0.1.0'\n").unwrap();
    script(&top.join("rustc"), "echo 'host: test-target'");
    let text = format!("error: current package believes it's in a workspace when it's not:\ncurrent:   {}\nworkspace: {}\n\nthis may be fixable by adding `w/a` to the `workspace.members` array of the manifest located at: {}\nAlternatively, to keep it out of the workspace, add the package to the `workspace.exclude` array, or add an empty `[workspace]` table to the package's manifest.",
        top.join("w/a/Cargo.toml").display(), top.join("w/Cargo.toml").display(), top.join("w/Cargo.toml").display());
    script(&top.join("cargo"), &format!("[[ $1 == metadata ]]\n/bin/cat <<'CARGO_ERROR' >&2\n{text}\nCARGO_ERROR\nexit 101"));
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
    let Err(cjin_runner::ListingError::Fatal(error)) = result else { panic!("{:?}", result.err()) };
    assert!(error.starts_with("1:"), "{error}");
    assert!(error.contains("current package believes it's in a workspace when it's not"), "{error}");
    assert!(error.contains("this may be fixable by adding `w/a`"), "{error}");
    assert!(!error.contains("tool-failed"), "{error}");
    assert!(!error.contains("left-out"), "{error}");
    assert_eq!(ToolFault::from_text(&error), None, "{error}");
}
