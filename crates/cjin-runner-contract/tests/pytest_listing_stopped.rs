// codechi:test rit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_runner::Runner;
use std::fs;

#[test]
fn a_requested_stop_marks_the_next_pytest_listing() {
    cjin_runner::request_stop();
    fixture::fixture("pytest", &["sample/test_ok.py"], |ctx| {
        fs::write(ctx.evaluator.top().join("sample/test_ok.py"), "def test_ok(): pass\n").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let pytest = cjin_runner_pytest::Pytest::new(ctx);
        let error = pytest.list(&ctx.config.runners[0], "sample").err().expect("the listing after the stop was not refused");
        assert!(error.stopped(), "{error:?}");
        let message = match error {
            cjin_runner::ListingError::Pending { message, .. } | cjin_runner::ListingError::Fatal(message) => message,
        };
        assert_eq!(message, "Listing sample was not started, because Jin was told to stop; it runs again on the next call.");
    });
}
