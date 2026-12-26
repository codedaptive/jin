// codechi:test zut
use crate::read_cut::read_cut;
use cjin_runner::{RunFault, StopKind};
use std::time::{Duration, Instant};

#[test]
fn read_cut_stops_only_at_or_after_the_bound() {
    let start = Instant::now();
    let later = start + Duration::from_secs(5);
    let cut = "the left-out read was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    for (label, now, within, expected) in [
        ("no bound", later, None, Ok(())),
        ("bound ahead", start, Some(later), Ok(())),
        ("bound now", later, Some(later), Err(RunFault::Stopped(StopKind::Bound, cut.to_string()))),
        ("bound passed", later, Some(start), Err(RunFault::Stopped(StopKind::Bound, cut.to_string()))),
    ] {
        assert_eq!(read_cut("the left-out read", now, within), expected, "{label}");
    }
}
