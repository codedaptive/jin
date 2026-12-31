// codechi:test rit
#[path = "python/fixture.rs"]
mod fixture;
use cjin_execution::Execution;
use cjin_runner_cargo::Cargo;
use std::fs;

#[test]
fn a_host_question_after_a_requested_stop_is_refused_as_cargo_metadata() {
    fixture::fixture("cargo", &["sample/Cargo.toml", "sample/a/Cargo.toml", "sample/a/lib.rs", "sample/b/Cargo.toml", "sample/b/lib.rs"], |ctx| {
        let top = ctx.evaluator.top();
        fs::write(top.join("sample/Cargo.toml"), "[workspace]\nmembers=['a','b']\n").unwrap();
        for name in ["a", "b"] {
            let root = top.join("sample").join(name);
            fs::create_dir(&root).unwrap();
            fs::write(root.join("Cargo.toml"), format!("[package]\nname='{name}'\nversion='0.1.0'\n[lib]\npath='lib.rs'\n")).unwrap();
            fs::write(root.join("lib.rs"), "").unwrap();
        }
        tracer_fake::settle(top, Some(ctx.state));
        let mut jin = ctx.config.clone();
        jin.runners[0].roots = vec!["sample/a".into(), "sample/b".into()];
        let cargo = Cargo::new(Execution { config: &jin, ..ctx }).read_only();
        cargo.prebuild_cargo(&["sample/a".into(), "sample/b".into()]);
        cjin_runner::request_stop();
        let error = cargo.workspace_meta("sample/b").unwrap_err();
        assert_eq!(error, cjin_runner::RunFault::Stopped(
            cjin_runner::StopKind::Refused,
            "cargo metadata was not started, because Jin was told to stop; it runs again on the next call.".into(),
        ).into());
    });
}
