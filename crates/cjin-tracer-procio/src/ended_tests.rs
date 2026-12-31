// codechi:test zut
use super::ended::ended;
use procio::Outcome;
use std::time::Duration;

#[test]
fn ended_preserves_the_exit_or_stop_reason() {
    for (outcome, code, why) in [
        (Outcome::Exited { code: 1 }, Some(1), ""),
        (Outcome::Told, None, "Jin was told to stop"),
        (Outcome::OverLimit, None, "it passed its 30 s deadline"),
        (Outcome::KilledByOther { signal: 9 }, None, "signal 9"),
    ] {
        let run = ended(&outcome, "suite", Duration::from_secs(30), None);
        assert_eq!((run.code, run.why.as_str()), (code, why), "{outcome:?}");
    }
}
