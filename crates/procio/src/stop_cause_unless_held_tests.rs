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
fn a_held_told_stop_is_not_sampled_and_ends_only_at_the_limit_or_when_due() {
    let told_at = Some(ms(2_000));
    for (name, limit, elapsed, due, kill_due) in [
        ("inside the grace", None, 6_500, false, false),
        ("grace due", None, 6_500, true, true),
        ("short of the limit", Some(7_000), 6_999, false, false),
        ("at the limit", Some(7_000), 7_000, false, true),
    ] {
        let spec = RunSpec {
            limit: limit.map(ms),
            hang_window: ms(3_000),
            ..RunSpec::new(Cmd::new("p"), PathBuf::from("log"))
        };
        let mut watch = HangWatch::new(spec.hang_window);
        StopCause::now(&spec, &mut watch, ms(0)..ms(0), 7, Some(ms(0)), None, false);
        let mut held = None;
        let first = StopCause::unless_held(&mut held, &spec, ms(6_000), told_at, false, || {
            StopCause::now(&spec, &mut watch, ms(6_000)..ms(6_000), 7, Some(ms(0)), told_at, false)
        });
        assert_eq!(first, (Some(StopCause::Told), false), "{name} at the signal tick");
        let before = watch.clone();
        let later = StopCause::unless_held(&mut held, &spec, ms(elapsed), told_at, due, || {
            StopCause::now(&spec, &mut watch, ms(elapsed)..ms(elapsed), 99, Some(ms(0)), told_at, due)
        });
        assert_eq!(later, (Some(StopCause::Told), kill_due), "{name}");
        assert_eq!(watch, before, "{name}");
    }
}
