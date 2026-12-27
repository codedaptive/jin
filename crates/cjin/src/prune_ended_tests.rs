// codechi:test zut
use crate::prune_ended::prune_ended;
use cjin_procedure::PruneCut;
use cjin_runner::{RunFault, StopKind};

#[test]
fn only_a_told_cut_ends_the_call_and_names_nothing() {
    for (row, pruned, expected) in [
        ("ok", Ok(()), Ok(())),
        ("told", Err(PruneCut::Told), Err(RunFault::Stopped(StopKind::Ended, String::new()))),
        ("bound", Err(PruneCut::Bound), Ok(())),
    ] {
        assert_eq!(prune_ended(pruned), expected, "{row}");
    }
}
