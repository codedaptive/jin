// codechi:test zut
use crate::launch_end::LaunchEnd::{PassedOver, Stopped};
use crate::launch_stop::launch_stop;
use cjin_runner::StopKind::{Bound, Refused};
use std::time::{Duration, Instant};

#[test]
fn launch_stop_names_the_end_that_came_first() {
    let base = Instant::now();
    let at = |second| base + Duration::from_secs(second);
    for (label, deadline, told, now, fits, expected) in [
        ("bound passed before a later signal", Some(1), Some(2), 3, true, Some(Stopped(Bound))),
        ("bound passed before a later signal, ready no", Some(1), Some(2), 3, false, Some(Stopped(Bound))),
        ("told stop strictly before the bound", Some(2), Some(1), 3, true, Some(Stopped(Refused))),
        ("told stop, bound still ahead, ready no", Some(9), Some(1), 3, false, Some(Stopped(Refused))),
        ("told stop, no bound", None, Some(1), 3, true, Some(Stopped(Refused))),
        ("same instant", Some(2), Some(2), 3, true, Some(Stopped(Bound))),
        ("no stop, bound passed", Some(1), None, 3, true, Some(Stopped(Bound))),
        ("no stop, bound at this moment", Some(3), None, 3, true, Some(Stopped(Bound))),
        ("no stop, ready no", None, None, 3, false, Some(PassedOver)),
        ("no stop, ready no, bound ahead", Some(9), None, 3, false, Some(PassedOver)),
        ("no stop, fits, bound ahead", Some(9), None, 3, true, None),
        ("no stop, fits, no bound", None, None, 3, true, None),
    ] {
        assert_eq!(launch_stop(deadline.map(at), told.map(at), at(now), fits), expected, "{label}");
    }
}
