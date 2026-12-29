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

    for (name, limit, window, told, initial_len, (elapsed, output_len, cpu), expected) in [
        ("told beats hung and over the limit", Some(5_000), 10_000, true, 7, (10_000, 7, Some(0)), Some(Told)),
        ("limit passed before the hang was proven", Some(5_000), 10_000, false, 7, (10_000, 7, Some(0)), Some(OverLimit)),
        ("hang proven before the limit", Some(5_000), 3_000, false, 7, (6_000, 7, Some(0)), Some(Hung)),
        ("tie goes to the limit", Some(5_000), 5_000, false, 7, (5_000, 7, Some(0)), Some(OverLimit)),
        ("over the limit at exactly the limit", Some(5_000), 10_000, false, 1, (5_000, 2, Some(0)), Some(OverLimit)),
        ("neither", Some(5_000), 10_000, false, 1, (4_999, 2, Some(0)), None),
        ("no limit set", None, 10_000, false, 1, (100_000, 2, None), None),
    ] {
        let spec = RunSpec {
            limit: limit.map(ms),
            hang_window: ms(window),
            ..RunSpec::new(Cmd::new("p"), PathBuf::from("log"))
        };
        let mut watch = HangWatch::new(spec.hang_window);
        assert_eq!(StopCause::now(&spec, &mut watch, ms(0)..ms(0), initial_len, Some(ms(0)), false), None, "{name} at 0 ms");
        let cause = StopCause::now(&spec, &mut watch, ms(elapsed)..ms(elapsed), output_len, cpu.map(ms), told);
        assert_eq!(cause, expected, "{name} at {elapsed} ms");
    }
}

#[test]
fn now_says_hung_once_the_output_is_quiet_for_the_quiet_window_whatever_the_cpu() {
    for (name, limit, samples) in [
        (
            "output restarts the quiet window",
            None,
            vec![(0, 1, None), (2_000, 2, None), (4_999, 2, None), (5_000, 2, Some(StopCause::Hung))],
        ),
        ("quiet before limit", Some(ms(5_000)), vec![(0, 1, None), (6_000, 1, Some(StopCause::Hung))]),
        ("limit before quiet", Some(ms(2_000)), vec![(0, 1, None), (4_000, 1, Some(StopCause::OverLimit))]),
    ] {
        let spec = RunSpec { limit, quiet: Some(ms(3_000)), ..RunSpec::new(Cmd::new("p"), PathBuf::from("log")) };
        let mut watch = HangWatch::new(spec.hang_window);
        for (elapsed, output_len, expected) in samples {
            let cause = StopCause::now(&spec, &mut watch, ms(elapsed)..ms(elapsed), output_len, Some(ms(elapsed)), false);
            assert_eq!(cause, expected, "{name} at {elapsed} ms");
        }
    }
}
