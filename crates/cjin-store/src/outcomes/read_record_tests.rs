// codechi:test zut
use super::read_record as read;
use crate::{Observation, RecordTime, UNREADABLE_TIME};
use cjin_rows::Reason;
use std::cell::Cell;

#[test]
fn read_record() {
    let (id, time, pass) = (Some("id"), Some(7), Some("pass"));
    for (label, forgotten, id, time, outcome, build, reason, duration, output, expected, calls) in [
        ("forgotten", None, None, None, None, Ok(None), Ok(None), Ok(None), Ok(()), Err("unreadable forgotten flag"), 0),
        ("id", Some(0), None, None, None, Ok(None), Ok(None), Ok(None), Ok(()), Err("unreadable id"), 0),
        ("time", Some(0), id, None, None, Ok(None), Ok(None), Ok(None), Ok(()), Err(UNREADABLE_TIME), 0),
        ("outcome", Some(0), id, time, None, Ok(None), Ok(None), Ok(None), Ok(()), Err("unreadable outcome"), 0),
        ("unknown", Some(0), id, time, Some("bogus"), Ok(None), Ok(None), Ok(None), Ok(()), Err("unknown outcome"), 0),
        ("build error", Some(0), id, time, pass, Err("broken set"), Err("bad reason"), Err("bad duration"), Err("bad output"), Err("broken set"), 1),
        ("reason error", Some(0), id, time, pass, Ok(None), Err("bad reason"), Err("bad duration"), Err("bad output"), Err("bad reason"), 2),
        ("duration error", Some(0), id, time, pass, Ok(None), Ok(None), Err("bad duration"), Err("bad output"), Err("bad duration"), 3),
        ("output error", Some(0), id, time, pass, Ok(None), Ok(None), Ok(None), Err("bad output"), Err("bad output"), 4),
        ("unmeasured", Some(0), id, time, pass, Ok(Some("build")), Ok(None), Ok(None), Ok(()), Ok((None, None)), 4),
        ("measured", Some(0), id, time, pass, Ok(Some("build")), Ok(None), Ok(Some(42)), Ok(()), Ok((None, Some(42))), 4),
        ("reason", Some(0), id, time, pass, Ok(Some("build")), Ok(Some(Reason::Exit(3))), Ok(Some(0)), Ok(()), Ok((Some(Reason::Exit(3)), Some(0))), 4),
    ] {
        let called = Cell::new(0);
        let count = || called.set(called.get() + 1);
        let result = read(forgotten, id, time, outcome, || {
            count();
            build.map(|value: Option<&str>| value.map(str::to_string)).map_err(str::to_string)
        }, || {
            count();
            reason.map_err(str::to_string)
        }, || {
            count();
            duration.map_err(str::to_string)
        }, || {
            count();
            output.map_err(str::to_string)
        });
        let expected = expected.map(|(reason, duration_ms)| Observation {
            id: "id".into(), time: RecordTime::At(7), outcome: "pass".into(), cjin: Some("build".into()), reason, duration_ms,
        }).map_err(str::to_string);
        assert_eq!(result, expected, "{label}");
        assert_eq!(called.get(), calls, "{label}");
    }
}
