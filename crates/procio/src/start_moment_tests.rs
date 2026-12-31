// codechi:test zut
use std::time::Instant;

use super::start_moment;
use crate::outcome::Outcome;

fn could_not_start() -> Outcome {
    Outcome::CouldNotStart { reason: "no job".to_owned() }
}

#[test]
fn a_failed_start_takes_the_seen_moment_and_any_other_outcome_leaves_it() {
    let at = Instant::now();
    let rows = [
        ("could not start, seen", could_not_start(), Some(at), Some(at), None),
        ("not installed, seen", Outcome::NotInstalled, Some(at), Some(at), None),
        ("failed wait, seen", Outcome::CouldNotFinish { reason: "wait failed".into(), met: at }, Some(at), None, Some(at)),
        ("exited, seen", Outcome::Exited { code: 0 }, Some(at), None, Some(at)),
        ("told, unseen", Outcome::Told, None, None, None),
    ];
    for (name, outcome, mut seen, failed, left) in rows {
        assert_eq!(start_moment(&outcome, &mut seen), failed, "{name}");
        assert_eq!(seen, left, "{name}");
    }
}

#[test]
fn a_failed_start_with_no_seen_moment_is_timed_now() {
    let mut seen = None;
    let before = Instant::now();
    let failed = start_moment(&could_not_start(), &mut seen);
    let after = Instant::now();
    assert!(failed.is_some_and(|at| before <= at && at <= after), "{failed:?}");
    assert_eq!(seen, None);
}
