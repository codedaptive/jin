// codechi:test zut
use crate::{catch_up_error::CatchUpError::{Behind, NotAsked, Unchanged}, said_on_catch_up::said_on_catch_up};
use cjin_ting::{NotReady::{NoIndex, Stopped}, StopKind::{Bound, Told}, TingError};

#[test]
fn only_a_bound_carries_the_last_answer() {
    for (name, error, said, expected) in [
        ("bound", Unchanged(TingError::NotReady(Stopped(Bound, "cut".into(), None))), Some("pendingChanges.added 1"),
            Unchanged(TingError::NotReady(Stopped(Bound, "cut".into(), Some("pendingChanges.added 1".into()))))),
        ("told", Unchanged(TingError::Stopped(Told, "stop".into())), Some("x"),
            Unchanged(TingError::Stopped(Told, "stop".into()))),
        ("behind", Behind("behind".into()), Some("x"), Behind("behind".into())),
        ("not asked", NotAsked, Some("x"), NotAsked),
        ("no index", Unchanged(TingError::NotReady(NoIndex)), Some("x"), Unchanged(TingError::NotReady(NoIndex))),
    ] {
        assert_eq!(said_on_catch_up(error, said.map(String::from)), expected, "{name}");
    }
}
