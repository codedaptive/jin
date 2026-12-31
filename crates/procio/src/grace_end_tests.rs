// codechi:test zut
use std::time::{Duration, Instant};

use crate::grace_end::grace_end;
use crate::StopCause::{Hung, Told};

#[test]
fn a_told_stop_has_grace_until_the_earlier_of_its_end_and_the_limit() {
    let signal = Instant::now();
    let after = |ms: u64| signal + Duration::from_millis(ms);
    let told = Some(Told);
    for (name, cause, stop_at, limit_at, now, kill_due, expected) in [
        ("no signal", told, None, None, after(0), false, None),
        ("signal with no limit", told, Some(signal), None, after(0), false, Some(after(2_000))),
        ("limit inside the grace", told, Some(signal), Some(after(1_000)), after(500), false, Some(after(1_000))),
        ("limit at the end of the grace", told, Some(signal), Some(after(2_000)), after(500), false, Some(after(2_000))),
        ("limit after the grace", told, Some(signal), Some(after(5_000)), after(500), false, Some(after(2_000))),
        ("grace already over", told, Some(signal), None, after(2_000), false, None),
        ("limit already passed", told, Some(signal), Some(after(1_000)), after(1_000), false, None),
        ("signalled before the limit, first seen past it", told, Some(signal), Some(after(1_000)), after(1_500), false, None),
        ("kill already due", told, Some(signal), None, after(500), true, None),
        ("root ended, no signal", None, None, None, after(0), false, None),
        ("root ended before the signal", None, Some(after(500)), None, after(0), false, None),
        ("root ended, first seen at the signal", None, Some(signal), None, after(0), false, Some(after(2_000))),
        ("root ended in the grace", None, Some(signal), None, after(500), false, Some(after(2_000))),
        ("root ended, limit inside the grace", None, Some(signal), Some(after(1_000)), after(500), false, Some(after(1_000))),
        ("root ended, second stop", None, Some(signal), None, after(500), true, None),
        ("hung", Some(Hung), Some(signal), None, after(500), false, None),
    ] {
        assert_eq!(grace_end(cause, stop_at, limit_at, now, kill_due), expected, "{name}");
    }
}
