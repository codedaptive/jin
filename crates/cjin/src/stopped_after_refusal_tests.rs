// codechi:test zut
use super::stopped_after_refusal;
use cjin_runner::{RunFault, StopKind};
use std::time::{Duration, Instant};

#[test]
fn ranks_refusal_against_stop_moment() {
    let t0 = Instant::now();
    let t1 = t0 + Duration::from_secs(1);
    let refusal = concat!(
        "a write reached a store Jin opened read-only and the store refused it (learn_program).\n",
        "tool fault: internal; slower path: the tests run by their own tool, without Jin",
    );
    let ranked = concat!(
        "4:finding: store not ready, nothing run: late\n",
        "finding: tool fault: store-not-ready; slower path: retry\n",
        "a write reached a store Jin opened read-only and the store refused it (learn_program).\n",
        "tool fault: internal; slower path: the tests run by their own tool, without Jin",
    );
    let told = "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.";
    let bound = "py:t was stopped at the bound --within gave this invocation after 20.0 s";
    let mut failures = Vec::new();
    for (row, ending, refused_at, stopped_at, stop, expected) in [
        (
            "refusal before told stop strips repeat", refusal, t0, Some(t1),
            RunFault::Stopped(StopKind::Ended, told.into()),
            RunFault::Failed(concat!(
                "4:finding: Jin was told to stop; it ended 0 runs and launched nothing more.\n",
                "a write reached a store Jin opened read-only and the store refused it (learn_program).\n",
                "tool fault: internal; slower path: the tests run by their own tool, without Jin",
            ).into()),
        ),
        (
            "refusal before bound moves stop ahead of body fault", refusal, t0, Some(t1),
            RunFault::Stopped(StopKind::Bound, concat!(
                "tool fault: git; slower path: g\n",
                "py:t was stopped at the bound --within gave this invocation after 20.0 s",
            ).into()),
            RunFault::Failed(concat!(
                "4:finding: py:t was stopped at the bound --within gave this invocation after 20.0 s\n",
                "finding: tool fault: git; slower path: g\n",
                "a write reached a store Jin opened read-only and the store refused it (learn_program).\n",
                "tool fault: internal; slower path: the tests run by their own tool, without Jin",
            ).into()),
        ),
        (
            "ranked ending retains its findings", ranked, t0, Some(t1),
            RunFault::Stopped(StopKind::Bound, bound.into()),
            RunFault::Failed(concat!(
                "4:finding: py:t was stopped at the bound --within gave this invocation after 20.0 s\n",
                "finding: store not ready, nothing run: late\n",
                "finding: tool fault: store-not-ready; slower path: retry\n",
                "a write reached a store Jin opened read-only and the store refused it (learn_program).\n",
                "tool fault: internal; slower path: the tests run by their own tool, without Jin",
            ).into()),
        ),
        (
            "refusal at told stop", refusal, t1, Some(t1),
            RunFault::Stopped(StopKind::Ended, told.into()),
            RunFault::Stopped(StopKind::Ended, concat!(
                "finding: a write reached a store Jin opened read-only and the store refused it (learn_program).\n",
                "finding: tool fault: internal; slower path: the tests run by their own tool, without Jin\n",
                "Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.",
            ).into()),
        ),
        (
            "refusal after bound", refusal, t1, Some(t0),
            RunFault::Stopped(StopKind::Bound, bound.into()),
            RunFault::Stopped(StopKind::Bound, concat!(
                "finding: a write reached a store Jin opened read-only and the store refused it (learn_program).\n",
                "finding: tool fault: internal; slower path: the tests run by their own tool, without Jin\n",
                "py:t was stopped at the bound --within gave this invocation after 20.0 s",
            ).into()),
        ),
    ] {
        let actual = stopped_after_refusal(ending, refused_at, stopped_at, stop);
        if actual != expected {
            failures.push(format!("{row}: got {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
