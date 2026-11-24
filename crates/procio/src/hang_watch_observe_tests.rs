use std::time::Duration;

use crate::hang_watch::HangWatch;

const WINDOW: Duration = Duration::from_secs(10);

fn secs(s: u64) -> Duration {
    Duration::from_secs(s)
}

fn ms(m: u64) -> Duration {
    Duration::from_millis(m)
}

#[test]
fn idle_and_silent_for_a_window_is_hung() {
    let mut watch = HangWatch::new(WINDOW);
    for at in 0..10 {
        assert!(!watch.observe(secs(at), 42, Some(ms(500))), "hung early at {at}s");
    }
    assert!(watch.observe(secs(10), 42, Some(ms(500))));
}

#[test]
fn exactly_at_the_window_boundary() {
    let mut watch = HangWatch::new(WINDOW);
    assert!(!watch.observe(secs(0), 0, Some(Duration::ZERO)));
    assert!(!watch.observe(ms(9_999), 0, Some(Duration::ZERO)));
    assert!(watch.observe(ms(10_000), 0, Some(Duration::ZERO)));
}

#[test]
fn output_growth_starts_the_quiet_again() {
    let mut watch = HangWatch::new(WINDOW);
    for at in 0..=8 {
        assert!(!watch.observe(secs(at), 1, Some(Duration::ZERO)));
    }
    assert!(!watch.observe(secs(9), 2, Some(Duration::ZERO)));
    assert!(!watch.observe(secs(10), 2, Some(Duration::ZERO)));
    assert!(!watch.observe(secs(18), 2, Some(Duration::ZERO)));
    assert!(watch.observe(secs(19), 2, Some(Duration::ZERO)));
}

#[test]
fn one_percent_cpu_across_the_window_is_not_hung() {
    let mut watch = HangWatch::new(WINDOW);
    assert!(!watch.observe(secs(0), 0, Some(secs(3))));
    // 100 ms over 10 s is exactly 1%: not under it.
    assert!(!watch.observe(secs(10), 0, Some(ms(3_100))));
}

#[test]
fn just_under_one_percent_across_the_window_is_hung() {
    let mut watch = HangWatch::new(WINDOW);
    assert!(!watch.observe(secs(0), 0, Some(secs(3))));
    assert!(watch.observe(secs(10), 0, Some(ms(3_099))));
}

#[test]
fn whole_second_cpu_steps_averaging_above_one_percent_are_not_hung() {
    // procps `ps` prints CPU in whole seconds: 1 s every 50 s is 2%, yet most samples show no change from the last.
    let mut watch = HangWatch::new(secs(100));
    let mut hung = false;
    for at in 0..=300 {
        let cpu = secs(at / 50);
        hung |= watch.observe(secs(at), 0, Some(cpu));
    }
    assert!(!hung);
}

#[test]
fn unreadable_cpu_is_never_hung_until_a_full_readable_window_passes() {
    let mut watch = HangWatch::new(WINDOW);
    for at in 0..=9 {
        assert!(!watch.observe(secs(at), 0, Some(Duration::ZERO)));
    }
    assert!(!watch.observe(secs(10), 0, None));
    for at in 11..=20 {
        assert!(!watch.observe(secs(at), 0, Some(Duration::ZERO)), "hung at {at}s");
    }
    assert!(watch.observe(secs(21), 0, Some(Duration::ZERO)));
}

#[test]
fn cpu_never_readable_is_never_hung() {
    let mut watch = HangWatch::new(WINDOW);
    for at in 0..=100 {
        assert!(!watch.observe(secs(at), 0, None));
    }
}

#[test]
fn samples_older_than_the_anchor_are_dropped() {
    let mut watch = HangWatch::new(WINDOW);
    for at in 0..=1_000 {
        watch.observe(secs(at), 0, Some(Duration::ZERO));
    }
    // The anchor (at 990 s) and the ten samples after it.
    assert_eq!(watch.samples.len(), 11);
}
