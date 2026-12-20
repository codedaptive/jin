// codechi:test zut
use crate::{Cargo, Execution};
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_tracer::Traced;
use std::path::Path;
use tracer_fake::Fake;

#[test]
fn trace_build_names_the_tracer_fault_whatever_the_build_returns() {
    let top = Path::new("/repo");
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec![], program: None }],
        ..Default::default()
    };
    let expected = "r: tracer could not start: could not make the scratch TMPDIR: x; built untraced: sample, tests whose build nothing tells cover every tracked file";
    let mut failed = Vec::new();
    for (label, code, over_limit, told, success) in [
        ("over_limit", None, true, false, false),
        ("told", None, false, true, false),
        ("failed build", Some(101), false, false, false),
        ("success", Some(0), false, false, true),
    ] {
        let tracer = Fake::new([Traced {
            code, over_limit, told, unseen: vec!["cargo (TracerCannotStart: could not make the scratch TMPDIR: x)".into()],
            ..Default::default()
        }]);
        let ctx = Execution {
            config: &config, tracked: &Default::default(), evaluator: &cjin_evaluator::Evaluator::new(top),
            state: Path::new("/repo/state"), tracer: &tracer, tools: None, events: None,
        };
        let runner = Cargo::new(ctx);
        let result = runner.trace_build(top, &[], &["sample".into()], &[], &[], "build-timeout");
        if result.is_ok() != success { failed.push(format!("{label}: unexpected result, error: {:?}", result.err())); }
        let notes = runner.notes();
        if notes != [expected] { failed.push(format!("{label}: notes {notes:?}, expected {expected}")); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
