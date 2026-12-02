use std::ops::Range;
use std::time::Duration;

use crate::hang_watch::HangWatch;

const WINDOW: Duration = Duration::from_secs(10);

fn secs(s: u64) -> Duration {
    Duration::from_secs(s)
}

fn ms(m: u64) -> Duration {
    Duration::from_millis(m)
}

/// A read with no width: the CPU was read at exactly `d`.
fn instant(d: Duration) -> Range<Duration> {
    d..d
}

#[test]
fn idle_and_silent_for_a_window_is_hung() {
    let mut watch = HangWatch::new(WINDOW);
    for at in 0..10 {
        assert!(!watch.observe(instant(secs(at)), 42, Some(ms(500))), "hung early at {at}s");
    }
    assert!(watch.observe(instant(secs(10)), 42, Some(ms(500))));
}

#[test]
fn exactly_at_the_window_boundary() {
    let mut watch = HangWatch::new(WINDOW);
    assert!(!watch.observe(instant(secs(0)), 0, Some(Duration::ZERO)));
    assert!(!watch.observe(instant(ms(9_999)), 0, Some(Duration::ZERO)));
    assert!(watch.observe(instant(ms(10_000)), 0, Some(Duration::ZERO)));
}

#[test]
fn output_growth_starts_the_quiet_again() {
    let mut watch = HangWatch::new(WINDOW);
    for at in 0..=8 {
        assert!(!watch.observe(instant(secs(at)), 1, Some(Duration::ZERO)));
    }
    assert!(!watch.observe(instant(secs(9)), 2, Some(Duration::ZERO)));
    assert!(!watch.observe(instant(secs(10)), 2, Some(Duration::ZERO)));
    assert!(!watch.observe(instant(secs(18)), 2, Some(Duration::ZERO)));
    assert!(watch.observe(instant(secs(19)), 2, Some(Duration::ZERO)));
}

#[test]
fn one_percent_cpu_across_the_window_is_not_hung() {
    let mut watch = HangWatch::new(WINDOW);
    assert!(!watch.observe(instant(secs(0)), 0, Some(secs(3))));
    // 100 ms over 10 s is exactly 1%: not under it.
    assert!(!watch.observe(instant(secs(10)), 0, Some(ms(3_100))));
}

#[test]
fn just_under_one_percent_across_the_window_is_hung() {
    let mut watch = HangWatch::new(WINDOW);
    assert!(!watch.observe(instant(secs(0)), 0, Some(secs(3))));
    assert!(watch.observe(instant(secs(10)), 0, Some(ms(3_099))));
}

#[test]
fn whole_second_cpu_steps_averaging_above_one_percent_are_not_hung() {
    // procps `ps` prints CPU in whole seconds: 1 s every 50 s is 2%, yet most samples show no change from the last.
    let mut watch = HangWatch::new(secs(100));
    let mut hung = false;
    for at in 0..=300 {
        let cpu = secs(at / 50);
        hung |= watch.observe(instant(secs(at)), 0, Some(cpu));
    }
    assert!(!hung);
}

#[test]
fn unreadable_cpu_is_never_hung_until_a_full_readable_window_passes() {
    let mut watch = HangWatch::new(WINDOW);
    for at in 0..=9 {
        assert!(!watch.observe(instant(secs(at)), 0, Some(Duration::ZERO)));
    }
    assert!(!watch.observe(instant(secs(10)), 0, None));
    for at in 11..=20 {
        assert!(!watch.observe(instant(secs(at)), 0, Some(Duration::ZERO)), "hung at {at}s");
    }
    assert!(watch.observe(instant(secs(21)), 0, Some(Duration::ZERO)));
}

#[test]
fn cpu_never_readable_is_never_hung() {
    let mut watch = HangWatch::new(WINDOW);
    for at in 0..=100 {
        assert!(!watch.observe(instant(secs(at)), 0, None));
    }
}

#[test]
fn samples_older_than_the_anchor_are_dropped() {
    let mut watch = HangWatch::new(WINDOW);
    for at in 0..=1_000 {
        watch.observe(instant(secs(at)), 0, Some(Duration::ZERO));
    }
    // The anchor (at 990 s) and the ten samples after it.
    assert_eq!(watch.samples.len(), 11);
}

#[test]
fn hung_only_when_the_read_spans_prove_a_whole_quiet_window() {
    // Window 2 s; the anchor's CPU (0) was read somewhere in 0..1 s, a later CPU of 24 ms somewhere in its span.
    // 2.5..3.5 s: only 2.5 s - 1 s = 1.5 s is proven between the readings, under the window, so not hung (timing
    // both at their read's end, 3.5 s - 1 s = 2.5 s and 24 ms * 100 = 2.4 s < 2.5 s, would call it hung).
    // 4.0..4.5 s: 4.0 s - 1 s = 3 s is proven, a window or more, and 2.4 s < 3 s, so hung.
    for (name, later, hung) in [
        ("read starts 1.5 s after the anchor's read ended", ms(2_500)..ms(3_500), false),
        ("read starts 3 s after the anchor's read ended", ms(4_000)..ms(4_500), true),
    ] {
        let mut watch = HangWatch::new(secs(2));
        assert!(!watch.observe(secs(0)..secs(1), 0, Some(Duration::ZERO)), "{name}: anchor");
        assert_eq!(watch.observe(later, 0, Some(ms(24))), hung, "{name}");
    }
}

#[test]
fn a_zero_window_is_never_hung() {
    // Spec s11: hung is under 1% of a CPU across the window. Across a zero window that is CPU * 100 < 0, which no run
    // meets, even a silent one using no CPU. Each read here is 500 ms long, so its end is after its start; the old
    // subtraction panicked on that. With a zero window every read is its own anchor.
    let mut watch = HangWatch::new(Duration::ZERO);
    for at in 0..=20 {
        assert!(!watch.observe(secs(at)..secs(at) + ms(500), 0, Some(Duration::ZERO)), "hung at {at}s");
    }
}
