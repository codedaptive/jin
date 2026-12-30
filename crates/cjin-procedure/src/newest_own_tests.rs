// codechi:test zut
use super::newest_own;
use cjin_store::{Observation, RecordTime, StoredObservation, StoredOutcome, UNREADABLE_KEY};

fn check_newest(readable: Vec<(&str, i64)>, own: Vec<(&str, &str)>, expected: Option<&str>) {
    let readable: Vec<Observation> = readable.into_iter()
        .map(|(id, time)| Observation { id: id.into(), outcome: "pass".into(), time: RecordTime::At(time), cjin: None, reason: None, duration_ms: None }).collect();
    let own: Vec<(String, String)> = own.into_iter().map(|(id, reason)| (id.into(), reason.into())).collect();
    let output = |id: &str| Ok((id != "no output").then(String::new));
    let record = |id: &str| {
        let time = match id {
            "gone" => return Ok(None),
            "u at 1" => 1,
            "u at 9" => 9,
            _ => return Err(format!("no record {id}")),
        };
        Ok(Some(StoredObservation {
            id: id.into(), test: "t".into(), key: "k".into(), time: RecordTime::At(time),
            outcome: StoredOutcome::Damaged("bad".into()), reason: None,
        }))
    };
    assert_eq!(newest_own(&readable, &own, output, record), Ok(expected.map(String::from)));
}

macro_rules! newest_rows {
    ($($name:ident: ($readable:expr, $own:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check_newest($readable, $own, $expected); })+
    };
}

newest_rows! {
    readable_newest_wins: (vec![("r", 5)], vec![("u at 1", "bad")], Some("r")),
    unread_newest_wins: (vec![("r", 5)], vec![("u at 9", "bad")], Some("u at 9")),
    gone_record_is_skipped: (vec![("r", 5)], vec![("gone", "bad")], Some("r")),
    only_a_gone_record: (vec![], vec![("gone", "bad")], None),
    readable_without_output_is_skipped: (vec![("r", 5), ("no output", 9)], vec![], Some("r")),
    only_a_readable_without_output: (vec![("no output", 9)], vec![], None),
    unreadable_key_is_skipped: (vec![("r", 5)], vec![("u at 9", UNREADABLE_KEY)], Some("r")),
    nothing: (vec![], vec![], None),
    a_tie_shows_the_id_that_sorts_first: (vec![("a", 5), ("b", 5)], vec![], Some("a")),
    a_tie_shows_the_id_that_sorts_first_in_either_order: (vec![("b", 5), ("a", 5)], vec![], Some("a")),
}

#[test]
fn outputs_are_read_before_a_record_read_latches() {
    let latched = std::cell::Cell::new(false);
    let output = |_: &str| Ok((!latched.get()).then(String::new));
    let record = |_: &str| -> Result<Option<StoredObservation>, String> {
        latched.set(true);
        Ok(None)
    };
    let readable = [Observation { id: "r".into(), outcome: "pass".into(), time: RecordTime::At(5), cjin: None, reason: None, duration_ms: None }];
    let own = [("u at 9".to_string(), "bad".to_string())];
    assert_eq!(newest_own(&readable, &own, output, record), Ok(Some("r".into())));
}
