// codechi:test zit
use super::*;
use cjin_tracer::Traced;
use std::time::Duration;

#[test]
fn a_retried_build_after_cargo_clean_keeps_the_first_deadline() {
    let Some(dir) = fixture() else { return };
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(300));
    let top = dir.join("work");
    let target = work_folder(&dir, &top, "a");
    let (metadata, first) = command_fixture::workspace(&top, "a", &target);
    let retry = Traced {
        output: first.output.lines().map(|line| {
            let mut message: serde_json::Value = serde_json::from_str(line).unwrap();
            message["fresh"] = false.into();
            message.to_string()
        }).collect::<Vec<_>>().join("\n"),
        unseen: vec!["compiler trace unavailable".into()],
        ..first.clone()
    };
    let log = dir.join("clean-calls");
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!(
        "case \"$*\" in\nclean\\ *) printf '%s\\n' \"$*\" >> '{}'; exit 0 ;;\n{metadata}\n*) exit 1 ;; esac",
        log.display()
    ));
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let store = store_memory::Memory::default();
    let tracer = tracer_fake::Fake::new([first, retry]);
    let tracked = Default::default();
    let ctx = Execution {
        config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &tracked, events: None, tools: None,
    };
    Cargo::new(ctx).with_build_reads(&store).prebuild_cargo(&["a".into()]);

    let cleans = fs::read_to_string(&log).unwrap_or_default();
    assert_eq!(cleans.lines().count(), 1, "{cleans}");
    let calls = tracer.calls.lock().unwrap();
    let builds: Vec<_> = calls.iter().filter(|call| call.args.first().is_some_and(|arg| arg == "build")).collect();
    assert!(builds.len() >= 2, "expected a retried traced build: {calls:?}");
    assert!(builds[0].limit <= Duration::from_secs(300), "first received {:?}", builds[0].limit);
    assert!(builds[1].limit < builds[0].limit, "retry received {:?} after {:?}", builds[1].limit, builds[0].limit);
}
