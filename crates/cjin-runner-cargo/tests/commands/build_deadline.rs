// codechi:test zit
use super::*;
use cjin_runner::ListingError;
use cjin_tracer::Traced;
use store_memory::Memory;

#[test]
fn a_build_past_its_deadline_names_the_timed_out_operation() {
    let Some(dir) = fixture() else { return };
    let (config, evaluator, _) = traced_workspace(&dir);
    for (listing, reason) in [(false, "build-timeout"), (true, "listing-timeout")] {
        let store = Memory::default();
        let tracer = tracer_fake::Fake::new([Traced { over_limit: true, code: None, ..Default::default() }]);
        let ctx = Execution {
            config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
            tracked: &Default::default(), events: None, tools: None,
        };
        let runner = Cargo::new(ctx, ctx.tracked);
        let runner = if listing { runner.listing_only() } else { runner }.with_build_reads(&store);
        let Err(ListingError::Fatal(error)) = runner.list(&config.runners[0], "a") else { panic!("expected {reason}") };
        assert!(error.starts_with("4:") && error.contains(reason), "{reason}: {error}");
    }
}
