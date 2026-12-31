use std::path::PathBuf;
use std::time::Duration;

use crate::hang_watch::HangWatch;
use crate::run_spec::RunSpec;
use crate::stop_cause::StopCause;
use crate::Cmd;

fn ms(m: u64) -> Duration {
    Duration::from_millis(m)
}

#[test]
fn told_first_then_the_earlier_moment_decides() {
    use StopCause::{Hung, OverLimit, Told};

    for (name, limit, window, signal, initial_len, (elapsed, output_len, cpu), expected) in [
        ("signal after limit", Some(5_000), 10_000, Some((7_000, true)), 7, (10_000, 7, Some(0)), (Some(OverLimit), true)),
        ("late signal in grace", Some(5_000), 10_000, Some((7_000, false)), 1, (7_000, 2, Some(0)), (Some(OverLimit), true)),
        ("signal past unseen limit", Some(5_000), 10_000, Some((5_001, true)), 1, (4_999, 2, Some(0)), (Some(OverLimit), true)),
        ("signal at the limit", Some(5_000), 10_000, Some((5_000, true)), 1, (5_000, 2, Some(0)), (Some(Told), true)),
        ("signal at onset", Some(5_000), 10_000, Some((3_000, false)), 1, (3_000, 2, Some(0)), (Some(Told), false)),
        ("early signal in grace", Some(5_000), 10_000, Some((3_000, false)), 1, (4_000, 2, Some(0)), (Some(Told), false)),
        ("early signal, limit in grace", Some(5_000), 10_000, Some((3_000, false)), 1, (5_000, 2, Some(0)), (Some(Told), true)),
        ("early signal past grace", Some(5_000), 10_000, Some((3_000, true)), 1, (4_000, 2, Some(0)), (Some(Told), true)),
        ("signal with no limit", None, 10_000, Some((3_000, true)), 1, (4_000, 2, None), (Some(Told), true)),
        ("signal before the hang moment", None, 3_000, Some((2_000, false)), 7, (6_000, 7, Some(0)), (Some(Told), false)),
        ("hang moment before the signal", None, 3_000, Some((4_000, false)), 7, (6_000, 7, Some(0)), (Some(Hung), true)),
        ("limit before the hang proof", Some(5_000), 10_000, None, 7, (10_000, 7, Some(0)), (Some(OverLimit), true)),
        ("hang proven before the limit", Some(5_000), 3_000, None, 7, (6_000, 7, Some(0)), (Some(Hung), true)),
        ("tie goes to the limit", Some(5_000), 5_000, None, 7, (5_000, 7, Some(0)), (Some(OverLimit), true)),
        ("over the limit at exactly the limit", Some(5_000), 10_000, None, 1, (5_000, 2, Some(0)), (Some(OverLimit), true)),
        ("neither", Some(5_000), 10_000, None, 1, (4_999, 2, Some(0)), (None, false)),
        ("no limit set", None, 10_000, None, 1, (100_000, 2, None), (None, false)),
    ] {
        let spec = RunSpec {
            limit: limit.map(ms),
            hang_window: ms(window),
            ..RunSpec::new(Cmd::new("p"), PathBuf::from("log"))
        };
        let mut watch = HangWatch::new(spec.hang_window);
        let primed = StopCause::now(&spec, &mut watch, ms(0)..ms(0), initial_len, Some(ms(0)), None, false);
        assert_eq!(primed, (None, false), "{name} at 0 ms");
        let told_at = signal.map(|(at, _)| ms(at));
        let due = signal.is_some_and(|(_, due)| due);
        let read = ms(elapsed)..ms(elapsed);
        let cause = StopCause::now(&spec, &mut watch, read, output_len, cpu.map(ms), told_at, due);
        assert_eq!(cause, expected, "{name} at {elapsed} ms");
    }
}
