// codechi:test zut
use crate::{catch_up_error::CatchUpError, kept_on_no_answer::kept_on_no_answer};
use cjin_ting::{NotReady, NotYetWhy, StopKind, TingError};

#[test]
fn kept_on_no_answer_answers() {
    use CatchUpError::{Behind, NotAsked, Unchanged};
    let stale = Unchanged(TingError::NotReady(NotReady::Stale("reindex recommended".into())));
    let silent = Unchanged(TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Silent(1) });
    let unasked = Unchanged(TingError::NotReady(NotReady::NotAsked));
    let stopped = Unchanged(TingError::NotReady(NotReady::Stopped(StopKind::Bound, "bound".into(), None)));
    let other = Unchanged(TingError::Other("failure".into()));
    let mut failures = Vec::new();
    for (name, kept, error, expected) in [
        ("not asked with kept", Some(stale.clone()), NotAsked, stale.clone()),
        ("silent with kept", Some(stale.clone()), silent.clone(), stale.clone()),
        ("not ready silent with kept", Some(stale.clone()), Unchanged(TingError::NotReady(NotReady::Silent(2))), stale.clone()),
        ("not ready silent without kept", None, Unchanged(TingError::NotReady(NotReady::Silent(2))), Unchanged(TingError::NotReady(NotReady::Silent(2)))),
        ("newer silence replaces kept silence", Some(Unchanged(TingError::NotReady(NotReady::Silent(2)))), Unchanged(TingError::NotReady(NotReady::Silent(1))), Unchanged(TingError::NotReady(NotReady::Silent(1)))),
        ("not asked replaces kept silence", Some(Unchanged(TingError::NotYet { folder: "/r".into(), why: NotYetWhy::Silent(2) })), NotAsked, NotAsked),
        ("not ready not asked with kept", Some(stale.clone()), unasked, stale.clone()),
        ("not asked without kept", None, NotAsked, NotAsked),
        ("silent without kept", None, silent.clone(), silent),
        ("stopped with kept", Some(stale.clone()), stopped.clone(), stopped),
        ("behind with kept", Some(stale.clone()), Behind("behind".into()), Behind("behind".into())),
        ("other with kept", Some(stale), other.clone(), other),
    ] {
        let actual = kept_on_no_answer(kept, error);
        if actual != expected { failures.push((name, actual, expected)); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
