use std::time::Instant;

use crate::exit_outcome::exit_outcome;
use crate::outcome::Outcome;
use crate::stop_cause::StopCause;

#[test]
fn exit_outcome_uses_the_stop_status_or_wait_failure() {
    let met = Instant::now();
    let rows = [
        ("told and exit", Some(0), None, Some(StopCause::Told), false, Outcome::Told),
        ("told and signal", None, Some(9), Some(StopCause::Told), true, Outcome::Told),
        ("hung and signal", None, Some(15), Some(StopCause::Hung), false, Outcome::Hung),
        ("hung and exit", Some(0), None, Some(StopCause::Hung), true, Outcome::Hung),
        ("over limit and signal", None, Some(9), Some(StopCause::OverLimit), false, Outcome::OverLimit),
        ("over limit and exit", Some(1), None, Some(StopCause::OverLimit), true, Outcome::OverLimit),
        ("exit 3", Some(3), None, None, false, Outcome::Exited { code: 3 }),
        ("exit 15", Some(15), None, None, true, Outcome::Exited { code: 15 }),
        ("signal", None, Some(15), None, false, Outcome::KilledByOther { signal: 15 }),
        ("signal requested", None, Some(15), None, true, Outcome::KilledByOther { signal: 15 }),
        ("code before signal", Some(3), Some(15), None, false, Outcome::Exited { code: 3 }),
        ("neither, requested", None, None, None, true, Outcome::Told),
        (
            "neither, not requested",
            None,
            None,
            None,
            false,
            Outcome::CouldNotFinish {
                reason: "the program ended with neither an exit code nor a signal".into(),
                met,
            },
        ),
    ];
    for (name, code, signal, stopped, requested, expected) in rows {
        assert_eq!(exit_outcome(code, signal, stopped, requested, met), expected, "{name}");
    }
}
