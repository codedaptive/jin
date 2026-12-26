use super::plan_fault::plan_fault;
use cjin_runner::{ListingError, RunFault::{Failed, Stopped}, StopKind::{Bound, Ended, Refused}};

#[test]
fn cargo_listing_faults_in_plan_and_prove() {
    let failed = "1:cargo metadata failed: error: broken\nCaused by: x";
    let stop = "Cargo stopped because Jin was told to stop";
    let refused = "Cargo was not started, because Jin was told to stop";
    let bound = "Cargo was stopped at the bound --within gave this invocation";
    for (read_only, fault, pending) in [
        (true, Failed("4:tool fault: tool-failed; slower path: retry".into()), None),
        (true, Failed("4:tool fault: tool-missing; slower path: install cargo".into()), None),
        (true, Failed("4:tool fault: lock-stale; slower path: cargo update".into()), None),
        (true, Failed("4:tool fault: left-out; slower path: include sample".into()), None),
        (true, Failed("4:tool fault: build-output-missing; slower path: rebuild".into()), None),
        (true, Failed("4:cargo stopped\ntool fault: listing-timeout; slower path: a longer limit".into()), None),
        (true, Failed("4:metadata failed\ntool fault: internal; slower path: cargo test".into()), None),
        (true, Failed(failed.into()), Some(("cargo metadata failed: error: broken\nCaused by: x\nNext: cjin prove.", None))),
        (true, Failed("Cargo needs a build.".into()), Some(("Cargo needs a build.\nNext: cjin prove.", None))),
        (true, Failed("a: not yet known. Next: cjin prove.".into()), Some(("a: not yet known. Next: cjin prove.", None))),
        (true, Failed(stop.into()), Some(("Cargo stopped because Jin was told to stop\nNext: cjin prove.", None))),
        (true, Stopped(Ended, stop.into()), Some((stop, Some(Ended)))),
        (true, Stopped(Refused, refused.into()), Some((refused, Some(Refused)))),
        (true, Stopped(Bound, bound.into()), Some((bound, Some(Bound)))),
        (false, Failed("4:metadata failed\ntool fault: internal; slower path: cargo test".into()), None),
        (false, Failed(failed.into()), None),
        (false, Failed("Cargo needs a build.".into()), None),
        (false, Failed(stop.into()), None),
        (false, Stopped(Ended, stop.into()), Some((stop, Some(Ended)))),
        (false, Stopped(Refused, refused.into()), Some((refused, Some(Refused)))),
        (false, Stopped(Bound, bound.into()), Some((bound, Some(Bound)))),
    ] {
        match (plan_fault(read_only, fault.clone()), pending) {
            (ListingError::Fatal(text), None) => assert_eq!(text, fault.message()),
            (ListingError::Pending { message, tracer_fault: false, tests, stop, fault: None }, Some(expected)) if tests.is_empty() => {
                assert_eq!((message.as_str(), stop), expected);
            }
            (other, _) => panic!("read_only={read_only}, {fault:?}: {other:?}"),
        }
    }
}
