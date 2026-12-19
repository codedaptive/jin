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
fn told_precedes_hung_then_over_the_limit() {
    for (name, limit, told, samples) in [
        (
            "told beats hung and over the limit",
            Some(ms(5_000)),
            true,
            vec![((0, 7, Some(0)), None), ((10_000, 7, Some(0)), Some(StopCause::Told))],
        ),
        (
            "hung beats over the limit",
            Some(ms(5_000)),
            false,
            vec![((0, 7, Some(0)), None), ((10_000, 7, Some(0)), Some(StopCause::Hung))],
        ),
        (
            "over the limit at exactly the limit",
            Some(ms(5_000)),
            false,
            vec![((0, 1, Some(0)), None), ((5_000, 2, Some(0)), Some(StopCause::OverLimit))],
        ),
        ("neither", Some(ms(5_000)), false, vec![((0, 1, Some(0)), None), ((4_999, 2, Some(0)), None)]),
        ("no limit set", None, false, vec![((0, 1, Some(0)), None), ((100_000, 2, None), None)]),
    ] {
        let spec = RunSpec { limit, hang_window: ms(10_000), ..RunSpec::new(Cmd::new("p"), PathBuf::from("log")) };
        let mut watch = HangWatch::new(spec.hang_window);
        for ((elapsed, output_len, cpu), expected) in samples {
            let cause = StopCause::now(&spec, &mut watch, ms(elapsed)..ms(elapsed), output_len, cpu.map(ms), told && elapsed > 0);
            assert_eq!(cause, expected, "{name} at {elapsed} ms");
        }
    }
}

#[test]
fn now_says_hung_once_the_output_is_quiet_for_the_quiet_window_whatever_the_cpu() {
    let spec = RunSpec { quiet: Some(ms(3_000)), ..RunSpec::new(Cmd::new("p"), PathBuf::from("log")) };
    let mut watch = HangWatch::new(spec.hang_window);
    for ((elapsed, output_len), expected) in [
        ((0, 1), None),
        ((2_000, 2), None),
        ((4_999, 2), None),
        ((5_000, 2), Some(StopCause::Hung)),
    ] {
        let cause = StopCause::now(&spec, &mut watch, ms(elapsed)..ms(elapsed), output_len, Some(ms(elapsed)), false);
        assert_eq!(cause, expected, "at {elapsed} ms");
    }
}
