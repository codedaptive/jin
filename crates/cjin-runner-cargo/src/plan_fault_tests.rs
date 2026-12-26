use super::plan_fault::plan_fault;
use cjin_runner::ListingError;

#[test]
fn cargo_listing_faults_in_plan_and_prove() {
    let failed = "1:cargo metadata failed: error: broken\nCaused by: x";
    let stop = "Cargo stopped because Jin was told to stop";
    let bound = "Cargo was stopped at the bound --within gave this invocation";
    for (read_only, error, pending) in [
        (true, "4:tool fault: tool-failed; slower path: retry", None),
        (true, "4:tool fault: tool-missing; slower path: install cargo", None),
        (true, "4:tool fault: lock-stale; slower path: cargo update", None),
        (true, "4:tool fault: left-out; slower path: include sample", None),
        (true, "4:tool fault: build-output-missing; slower path: rebuild", None),
        (true, "4:cargo stopped\ntool fault: listing-timeout; slower path: a longer limit", None),
        (true, "4:metadata failed\ntool fault: internal; slower path: cargo test", None),
        (true, failed, Some("cargo metadata failed: error: broken\nCaused by: x\nNext: cjin prove.")),
        (true, "Cargo needs a build.", Some("Cargo needs a build.\nNext: cjin prove.")),
        (true, "a: not yet known. Next: cjin prove.", Some("a: not yet known. Next: cjin prove.")),
        (true, stop, Some(stop)),
        (true, bound, Some(bound)),
        (false, "4:metadata failed\ntool fault: internal; slower path: cargo test", None),
        (false, failed, None),
        (false, "Cargo needs a build.", None),
        (false, stop, Some(stop)),
        (false, bound, Some(bound)),
    ] {
        match (plan_fault(read_only, error.into()), pending) {
            (ListingError::Fatal(text), None) => assert_eq!(text, error),
            (ListingError::Pending { message, tracer_fault: false, tests, fault: None }, Some(expected)) if tests.is_empty() => {
                assert_eq!(message, expected);
            }
            (other, _) => panic!("read_only={read_only}, {error}: {other:?}"),
        }
    }
}
