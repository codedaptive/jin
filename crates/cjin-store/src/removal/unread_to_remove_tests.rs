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
    let unknown = |id: &str, key: &str, time| StoredResult {
        unread: Some(crate::UNREADABLE_FORGOTTEN.into()), ..row(id, key, false, time, true)
    };
    let mut failures = Vec::new();
    for (case, rows, expected) in [
        ("a chosen unknown flag is a kept result", vec![unknown("held", "a", At(1)), row("u", "a", false, At(3), true)], vec![]),
        ("an unchosen unknown flag is not", vec![unknown("x", "a", At(1)), row("u", "a", false, At(3), true)], vec!["x", "u"]),
        ("unknown flag does not displace the unread record", vec![row("k", "a", false, At(1), false), unknown("x", "a", At(5)), row("u", "a", false, At(3), true)], vec![]),
        ("unknown flag does not raise the code time", vec![row("k", "a", false, At(1), false), unknown("x", "a", At(5)), row("u", "a", false, At(3), true), row("n", "b", false, At(6), false)], vec![]),
        ("a cleared record does not raise its code's time", vec![row("k", "a", false, At(1), false), row("u", "a", false, At(3), true), row("f", "a", true, At(5), true), row("n", "b", false, At(6), false)], vec![]),
        ("a removed record does not raise its code's time", vec![row("k", "a", false, At(1), false), row("u", "a", false, At(3), true), row("gone", "a", false, At(5), true), row("n", "b", false, At(6), false)], vec![]),
        ("a surviving record with an unreadable time raises its code's time", vec![row("k", "a", false, At(1), false), row("u", "a", false, At(3), true), row("v", "a", false, Unreadable, true), row("n", "b", false, At(6), false)], vec!["u"]),
        ("an unchosen unknown flag on another code does not set the latest time", vec![row("k", "a", false, At(1), false), unknown("x", "b", At(5)), row("u", "b", false, At(3), true)], vec![]),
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
        if named != expected {
            failures.push(format!("{case}: got {named:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
