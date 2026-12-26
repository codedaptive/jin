// codechi:test rit
#[path = "python/fixture.rs"]
mod fixture;
use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_cargo::Cargo;
use std::{fs, time::{Duration, Instant}};

#[test]
fn a_build_after_a_requested_stop_is_refused_before_it_launches() {
    fixture::fixture("cargo", &["sample/Cargo.toml", "sample/lib.rs"], |ctx| {
        let root = ctx.evaluator.top().join("sample");
        fs::write(root.join("Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\n[lib]\npath='lib.rs'\n").unwrap();
        fs::write(root.join("lib.rs"), "").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let tracer = tracer_fake::Fake::new([cjin_tracer::Traced { code: Some(0), ..Default::default() }]);
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(Execution { tracer: &tracer, ..ctx }).with_build_reads(&store);
        cargo.workspace_meta("sample").unwrap();
        cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(40));
        cjin_runner::request_stop();
        let error = cargo.list(&ctx.config.runners[0], "sample").err().unwrap();
        assert!(tracer.calls.lock().unwrap().is_empty());
        let ListingError::Pending { message, stop, .. } = error else { panic!("{error:?}") };
        assert_eq!(stop, Some(cjin_runner::StopKind::Refused), "{message}");
        assert!(message.contains("the Cargo build was not started, because Jin was told to stop; it runs again on the next call."), "{message}");
    });
}
