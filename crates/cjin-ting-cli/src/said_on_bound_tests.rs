// codechi:test zut
use crate::said_on_bound::said_on_bound;
use cjin_ting::{NotReady::{NoIndex, Stopped}, StopKind::{Bound, Told}};

#[test]
fn only_a_bound_carries_the_last_answer() {
    for (name, state, said, expected) in [
        ("bound", Stopped(Bound, "cut".into(), None), Some("pendingChanges.modified 12"),
            Stopped(Bound, "cut".into(), Some("pendingChanges.modified 12".into()))),
        ("none given", Stopped(Bound, "cut".into(), None), None, Stopped(Bound, "cut".into(), None)),
        ("told", Stopped(Told, "stop".into(), None), Some("x"), Stopped(Told, "stop".into(), None)),
        ("no index", NoIndex, Some("x"), NoIndex),
    ] {
        assert_eq!(said_on_bound(state, said.map(String::from)), expected, "{name}");
    }
}
