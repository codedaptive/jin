// codechi:test zut
use crate::kept_on_silent::kept_on_silent;
use cjin_ting::{NotReady::{NotYet, Silent, Stale}, NotYetWhy::{self, Building, Queued}};

#[test]
fn kept_on_silent_answers() {
    let mut failures = Vec::new();
    for (prior, silent, expected) in [
        (Some(Silent(4)), Silent(1), Silent(1)),
        (Some(NotYet(NotYetWhy::Silent(4))), Silent(2), Silent(2)),
        (Some(Silent(3)), NotYet(NotYetWhy::Silent(2)), NotYet(NotYetWhy::Silent(2))),
        (Some(NotYet(Queued(3))), Silent(2), NotYet(Queued(3))),
        (Some(Stale("x".into())), Silent(2), Stale("x".into())),
        (Some(NotYet(Building)), NotYet(NotYetWhy::Silent(1)), NotYet(Building)),
        (None, Silent(4), Silent(4)),
    ] {
        let actual = kept_on_silent(prior.clone(), silent.clone());
        if actual != expected {
            failures.push(format!("{prior:?}, {silent:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
