// codechi:test zut
use super::*;
use crate::RecordTime::{self, At, Unreadable};

#[test]
fn an_unread_record_stays_only_while_it_hides_a_kept_result() {
    let serials = std::cell::Cell::new(1);
    let row = |id: &str, key: &str, forgotten, time: RecordTime, unread: bool| StoredResult {
        serial: serials.replace(serials.get() + 1), id: id.into(), key: key.into(), outcome: "pass".into(), forgotten, made: None, time,
        unread: unread.then(|| "its outcome cannot be read".into()),
    };
    for (case, rows, expected) in [
        ("keyless, equal time", vec![row("k", "a", false, At(3), false), row("u", "", false, At(3), true)], vec![]),
        ("keyless, every kept result newer", vec![row("k", "a", false, At(4), false), row("u", "", false, At(3), true)], vec!["u"]),
        ("same code", vec![row("k", "a", false, At(1), false), row("u", "a", false, At(3), true)], vec![]),
        ("another code, newest of the test", vec![row("k", "a", false, At(1), false), row("u", "b", false, At(3), true)], vec![]),
        ("another code, tied newest", vec![row("k", "a", false, At(3), false), row("u", "b", false, At(3), true)], vec![]),
        ("another code, not the newest", vec![row("k", "a", false, At(1), false), row("u", "b", false, At(3), true), row("n", "c", false, At(5), false)], vec!["u"]),
        ("older of two on one code", vec![row("k", "a", false, At(1), false), row("u", "a", false, At(3), true), row("v", "a", false, At(5), true)], vec!["u"]),
        ("unreadable time", vec![row("k", "a", false, At(i64::MAX), false), row("u", "", false, Unreadable, true)], vec![]),
        ("only a cleared result", vec![row("k", "a", true, At(1), false), row("u", "a", false, At(3), true)], vec!["u"]),
        ("only a removed result", vec![row("gone", "a", false, At(1), false), row("u", "a", false, At(3), true)], vec!["u"]),
        ("chosen", vec![row("held", "b", false, At(3), true)], vec![]),
        ("keyless chosen, no readable result", vec![row("held", "", false, At(3), true), row("u", "", false, At(2), true)], vec!["u"]),
    ] {
        let gone = rows.iter().filter(|r| r.id == "gone").map(std::ptr::from_ref).collect();
        let answer = unread_to_remove(&rows, &gone, |r| r.id == "held");
        let named: Vec<_> = rows.iter().filter(|r| answer.contains(&std::ptr::from_ref(*r))).map(|r| r.id.as_str()).collect();
        assert_eq!(named, expected, "{case}");
    }
}
