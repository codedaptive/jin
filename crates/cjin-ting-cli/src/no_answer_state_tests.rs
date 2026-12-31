// codechi:test zut
use crate::no_answer_state::no_answer_state;
use cjin_ting::{NotReady, NotYetWhy};

#[test]
fn holds_only_for_a_silent_or_unasked_state() {
    let mut failures = Vec::new();
    for (name, state, expected) in [
        ("silent", NotReady::Silent(3), true),
        ("not yet, silent", NotReady::NotYet(NotYetWhy::Silent(3)), true),
        ("not asked", NotReady::NotAsked, true),
        ("old text is not special", NotReady::Failed("stale: not asked: the call's deadline had passed".into()), false),
        ("another failure", NotReady::Failed("exit status: 1: broken".into()), false),
        ("not yet, building", NotReady::NotYet(NotYetWhy::Building), false),
        ("stale", NotReady::Stale("1 file pending".into()), false),
    ] {
        if no_answer_state(&state) != expected { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
