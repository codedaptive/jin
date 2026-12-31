// codechi:test rit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_cases::TestCase;
use cjin_execution::Execution;
use cjin_runner::{RunFault, StopKind};
use cjin_runner_cargo::Cargo;
use std::fs;

#[test]
fn prebuild_selected_refuses_a_told_stop_before_launching() {
    fixture::fixture("cargo", &["sample/Cargo.toml", "sample/lib.rs"], |ctx| {
        let root = ctx.evaluator.top().join("sample");
        fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\n[lib]\npath='lib.rs'\n").unwrap();
        fs::write(root.join("lib.rs"), "").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let tracer = tracer_fake::Fake::new([cjin_tracer::Traced { code: Some(0), ..Default::default() }]);
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(Execution { tracer: &tracer, ..ctx }).with_build_reads(&store);
        cargo.workspace_meta("sample").unwrap();
        let case = TestCase::parse("r:sample/unit/sample::test", &ctx.config.runners[0]).unwrap();
        cjin_runner::request_stop();
        let result = cargo.prebuild_selected(&[(case, vec![])], 1);
        assert!(tracer.calls.lock().unwrap().is_empty(), "a build was launched after the stop");
        let Err(RunFault::Stopped(StopKind::Refused, _)) = result else { panic!("{result:?}") };
    });
}
