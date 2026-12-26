// codechi:test zut
use super::made_missing;
use crate::RecordTime::{At, Unreadable};

#[test]
fn a_key_is_missing_when_its_newest_record_is_not_newer_than_the_cutoff() {
    for (case, newest, cutoff, expected) in [
        ("no unreadable record", Some(At(5)), None, false),
        ("older", Some(At(4)), Some(At(5)), true),
        ("equal time is not newer", Some(At(5)), Some(At(5)), true),
        ("newer answers", Some(At(6)), Some(At(5)), false),
        ("no readable record", None, Some(At(5)), true),
        ("nothing at all", None, None, false),
        ("unreadable cutoff exceeds maximum", Some(At(i64::MAX)), Some(Unreadable), true),
        ("unreadable times are equal", Some(Unreadable), Some(Unreadable), true),
        ("unreadable newest exceeds cutoff", Some(Unreadable), Some(At(5)), false),
        ("unreadable newest without cutoff", Some(Unreadable), None, false),
        ("no newest with unreadable cutoff", None, Some(Unreadable), true),
    ] {
        assert_eq!(made_missing(newest, cutoff), expected, "{case}");
    }
}
