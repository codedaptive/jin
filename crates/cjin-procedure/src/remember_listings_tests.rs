use super::{listing_action, terminal_reason, ListingAction};
use cjin_discovery::Refused;
use cjin_runner::StopKind;

#[test]
fn terminal_reasons_belong_only_to_their_source() {
    let refused = Refused {
        stopped: Some(("py:b".into(), "listing-timeout".into(), StopKind::Ended)),
        unkept: vec![("py:a".into(), "py:a: input changed".into(), Vec::new())],
        ..Default::default()
    };
    for (source, reason) in [
        ("py:a", Some("py:a: input changed")),
        ("py:b", Some("listing-timeout")),
        ("py:ab", None),
    ] {
        assert_eq!(terminal_reason(&refused, source), reason, "{source}");
    }
}

#[test]
fn cut_sources_get_no_note_but_earlier_timeouts_are_recorded() {
    for kind in [StopKind::Bound, StopKind::Ended, StopKind::Refused] {
        let refused = Refused {
            stopped: Some(("py:b".into(), "cut".into(), kind)),
            faulted: vec![("py:a".into(), "listing-timeout".into())],
            ..Default::default()
        };
        for draft in [false, true] {
            assert!(matches!(listing_action(Ok(&refused), "py:b", draft), ListingAction::Skip), "{kind:?}");
            assert!(matches!(listing_action(Ok(&refused), "py:a", draft), ListingAction::Record(_)), "{kind:?}");
        }
    }
}

#[test]
fn discovery_error_is_the_draft_note_reason() {
    assert!(matches!(listing_action(Err("inventory-error"), "py:a", true), ListingAction::Note("inventory-error")));
}
