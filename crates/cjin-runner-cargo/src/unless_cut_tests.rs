// codechi:test zut
use crate::call_store::fixture::with_reads;
use cjin_runner::{Ending, MetFault, RunError, RunFault::{Failed, Stopped}, StopKind::{Bound, Ended}};
use std::time::Instant;

#[test]
fn only_a_cut_is_returned_and_it_takes_the_owners_fault() {
    let bound = "x was stopped at the bound --within gave this invocation. Give a larger --within, or none.";
    let told = "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let fault = MetFault::new("t", "t", "boom", "tool-failed", Instant::now());
    let cut = |stop, message: &str, fault| Err(RunError::from(Ending::Bounded { message: message.into(), stop }).with_fault(fault));
    for (name, result, expected, left) in [
        ("an answer", Ok(7), Ok(Some(7)), Some(fault.clone())),
        ("cut at the bound", Err(Stopped(Bound, bound.into())), cut(Bound, bound, Some(fault.clone())), None),
        ("told to stop", Err(Stopped(Ended, told.into())), cut(Ended, told, None), Some(fault.clone())),
        ("another error", Err(Failed("no stored build reads".into())), Ok(None), Some(fault.clone())),
    ] {
        with_reads(Ok(None), |runner| {
            runner.bound_faults.record("p", fault.clone());
            assert_eq!(runner.unless_cut("p", result), expected, "{name}");
            assert_eq!(runner.bound_faults.take("p"), left, "{name}");
        });
    }
}
