// codechi:test zut
use super::failed_look;
use procio::StopCause;
use std::time::Instant;

#[test]
fn failed_look_answers_as_procio_failed_wait() {
    for (name, reached, requested, expected) in [
        ("nothing reached", None, false, Err("boom".to_owned())),
        ("a stop requested", None, true, Ok(StopCause::Told)),
        ("the own limit", Some(StopCause::OverLimit), false, Ok(StopCause::OverLimit)),
        ("the bound", Some(StopCause::Bound), false, Ok(StopCause::Bound)),
        ("a reached own limit keeps its answer", Some(StopCause::OverLimit), true, Ok(StopCause::OverLimit)),
        ("a reached bound keeps its answer", Some(StopCause::Bound), true, Ok(StopCause::Bound)),
    ] {
        assert_eq!(failed_look(reached, requested, "boom".to_owned(), Instant::now()), expected, "{name}");
    }
}
