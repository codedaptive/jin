// codechi:test rit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_runner::{ListingError, Runner, StopKind};
use std::fs;

#[test]
fn a_requested_stop_marks_the_next_pytest_listing() {
    cjin_runner::request_stop();
    fixture::fixture("pytest", &["sample/test_ok.py"], |ctx| {
        fs::write(ctx.evaluator.top().join("sample/test_ok.py"), "def test_ok(): pass\n").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let pytest = cjin_runner_pytest::Pytest::new(ctx);
        let error = pytest.list(&ctx.config.runners[0], "sample").err().expect("the listing after the stop was not refused");
        let ListingError::Pending { message, stop: Some(StopKind::Refused), .. } = error else {
            panic!("the listing after the stop was not refused by the stop: {error:?}");
        };
        assert_eq!(message, "Listing sample was not started, because Jin was told to stop; it runs again on the next call.");
    });
}
