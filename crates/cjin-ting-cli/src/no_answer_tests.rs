// codechi:test zut
use crate::no_answer::no_answer;
use cjin_ting::{NotReady, NotYetWhy, TingError};

#[test]
fn holds_only_for_a_silent_or_unasked_question() {
    let not_yet = |why| TingError::NotYet { folder: "/r".into(), why };
    let mut failures = Vec::new();
    for (name, error, expected) in [
        ("silent", not_yet(NotYetWhy::Silent(3)), true),
        ("not asked", TingError::NotReady(NotReady::NotAsked), true),
        ("old text is not special", TingError::Other("stale: not asked: the call's deadline had passed".into()), false),
        ("another failure", TingError::Other("exit status: 1: broken".into()), false),
        ("building", not_yet(NotYetWhy::Building), false),
        ("not ready, silent", TingError::NotReady(NotReady::Silent(3)), false),
    ] {
        if no_answer(&error) != expected { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
