// codechi:test zut
use crate::{NotReady::*, NotYetWhy, StopKind};

#[test]
fn display() {
    for (reason, expected) in [
        (Missing, "Ting is not installed: put ccting on PATH or set CJIN_CCTING to its path"),
        (TooOld("1.0.0".into()), "Ting 1.0.0 is too old: Jin needs Ting 1.0.1 or later"),
        (NoIndex, "Ting has no index of this folder: run ccting init"),
        (NotAsked, "the Ting wait ended before Jin could ask again"),
        (Incomplete("partial".into()), "Ting's index is incomplete: partial"),
        (Stale("lib.rs".into()), "Ting's index is stale: lib.rs"),
        (NotYet(NotYetWhy::Building), "Ting is still building its index"),
        (NotYet(NotYetWhy::Queued(4)), "Ting has the index queued at place 4"),
        (NotYet(NotYetWhy::Silent(12)), "Ting did not answer within 12 s"),
        (Silent(60), "Ting did not answer within 60 s"),
        (Stopped(StopKind::Bound, "x".into(), None), "Ting was stopped: x"),
        (Stopped(StopKind::Told, "x".into(), None), "Ting was stopped: x"),
        (Failed("busy".into()), "Ting failed: busy"),
        (CutShort("depth".into()), "Ting cut its answer short: depth"),
        (PlainText("oops".into()), "Ting answered plain text where JSON was asked: oops"),
    ] {
        let shown = reason.to_string();
        assert_eq!(shown, expected, "{reason:?}");
        assert!(!shown.contains("was stopped at the bound"), "{reason:?}");
    }
}
