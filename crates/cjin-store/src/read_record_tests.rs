// codechi:test zut
use super::read_record as read;
use crate::{Observation, RecordTime, UNREADABLE_TIME};
use std::cell::Cell;

#[test]
fn read_record() {
    for (label, forgotten, id, time, outcome, build, expected, called) in [
        ("forgotten", None, None, None, None, Ok(None), Err("unreadable forgotten flag"), false),
        ("id", Some(0), None, None, None, Ok(None), Err("unreadable id"), false),
        ("time", Some(0), Some("id"), None, None, Ok(None), Err(UNREADABLE_TIME), false),
        ("outcome", Some(0), Some("id"), Some(7), None, Ok(None), Err("unreadable outcome"), false),
        ("unknown", Some(0), Some("id"), Some(7), Some("bogus"), Ok(None), Err("unknown outcome"), false),
        ("build error", Some(0), Some("id"), Some(7), Some("pass"), Err("broken set"), Err("broken set"), true),
        ("readable", Some(0), Some("id"), Some(7), Some("pass"), Ok(Some("build")), Ok(()), true),
    ] {
        let invoked = Cell::new(false);
        let result = read(forgotten, id, time, outcome, || {
            invoked.set(true);
            build.map(|value| value.map(str::to_string)).map_err(str::to_string)
        });
        match expected {
            Ok(()) => assert_eq!(result, Ok(Observation {
                id: "id".into(), time: RecordTime::At(7), outcome: "pass".into(), cjin: Some("build".into()),
            }), "{label}"),
            Err(reason) => assert_eq!(result, Err(reason.into()), "{label}"),
        }
        assert_eq!(invoked.get(), called, "{label}");
    }
}
