// codechi:test zit
use super::*;
use store_memory::Memory;

#[test]
fn a_target_holding_the_checkout_is_bypassed_without_locking_it() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let output = dir.join("cargo-target/0");
    let (commands, fresh) = artifacts::workspace(&top, "a", &output);
    let commands = commands.replace(output.to_str().unwrap(), r#"'"${CARGO_TARGET_DIR:-$JIN_COMMANDS_FIXTURE}"'"#);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("case \"$*\" in\n{commands}\n*) exit 1 ;; esac"));
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let store = Memory::default();
    let tracer = tracer_fake::Fake::new([rebuild::recompiled(&fresh), Default::default()]);
    let ctx = Execution {
        config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &["hidden".to_owned()].into(), events: None, tools: None,
    };
    let runner = Cargo::new(ctx, ctx.tracked).with_build_reads(&store);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    runner.run(&case).unwrap();
    let calls = tracer.calls.lock().unwrap();
    assert!(calls[0].env.contains(&("CARGO_TARGET_DIR".into(), output.display().to_string())));
    assert!(!dir.join(".cjin-lock").exists());
}
