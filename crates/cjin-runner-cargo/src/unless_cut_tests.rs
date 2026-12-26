// codechi:test zut
use crate::call_store::fixture::with_reads;
use cjin_runner::{MetFault, RunError};
use std::time::Instant;

#[test]
fn only_a_cut_is_returned_and_it_takes_the_owners_fault() {
    let bound = "x was stopped at the bound --within gave this invocation. Give a larger --within, or none.";
    let told = "x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let fault = MetFault::new("t", "t", "boom", "tool-failed", Instant::now());
    let cut = |message: &str, fault| Err(RunError::Bounded { message: message.into(), kept: vec![], fault });
    for (name, result, expected, left) in [
        ("an answer", Ok(7), Ok(Some(7)), Some(fault.clone())),
        ("cut at the bound", Err(bound), cut(bound, Some(fault.clone())), None),
        ("told to stop", Err(told), cut(told, None), Some(fault.clone())),
        ("another error", Err("no stored build reads"), Ok(None), Some(fault.clone())),
    ] {
        with_reads(Ok(None), |runner| {
            runner.bound_faults.record("p", fault.clone());
            assert_eq!(runner.unless_cut("p", result), expected, "{name}");
            assert_eq!(runner.bound_faults.take("p"), left, "{name}");
        });
    }
}
