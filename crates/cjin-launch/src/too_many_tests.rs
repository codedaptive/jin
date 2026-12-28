// codechi:test zut
use super::too_many;
use cjin_runner::{Ending, MetFault, RunError};
use std::time::Instant;

#[test]
fn too_many_results_are_an_internal_fault_naming_the_count_and_the_cause() {
    let fault = MetFault::new("swift", "swift test", "wait failed", "tool-failed", Instant::now());
    let slower = "\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    for (asked, fault, expected) in [
        (1, None, format!("4:a: the runner handed back 3 results for 1 test after no result; none is kept{slower}")),
        (2, Some(&fault), format!("4:a: the runner handed back 3 results for 2 tests after swift: swift test: wait failed; none is kept{slower}")),
    ] {
        assert_eq!(too_many("a", 3, asked, "no result", fault), RunError::from(Ending::Fatal(expected)));
    }
}
