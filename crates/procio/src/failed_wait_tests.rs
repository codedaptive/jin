// codechi:test zut
use std::time::Instant;

use super::failed_wait;
use crate::outcome::Outcome;
use crate::stop_cause::StopCause;

#[test]
fn failed_wait_uses_the_stop_or_records_the_wait_failure() {
    let met = Instant::now();
    let rows = [
        ("told, not requested", Some(StopCause::Told), false, Outcome::Told),
        ("told, requested", Some(StopCause::Told), true, Outcome::Told),
        ("hung, not requested", Some(StopCause::Hung), false, Outcome::Hung),
        ("hung, requested", Some(StopCause::Hung), true, Outcome::Hung),
        ("over limit, not requested", Some(StopCause::OverLimit), false, Outcome::OverLimit),
        ("over limit, requested", Some(StopCause::OverLimit), true, Outcome::OverLimit),
        ("bound, not requested", Some(StopCause::Bound), false, Outcome::Told),
        ("bound, requested", Some(StopCause::Bound), true, Outcome::Told),
        ("no stop, requested", None, true, Outcome::Told),
        (
            "no stop, not requested",
            None,
            false,
            Outcome::CouldNotFinish { reason: "wait failed".into(), met },
        ),
    ];
    for (name, stopped, requested, expected) in rows {
        assert_eq!(failed_wait(stopped, requested, "wait failed".into(), met), expected, "{name}");
    }
}
