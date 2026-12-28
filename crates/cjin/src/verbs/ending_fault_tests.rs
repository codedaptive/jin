use super::ending_fault::ending_fault;
use cjin_cases::ToolFault;
use cjin_runner::MetFault;
use std::time::{Duration, Instant};

#[test]
fn first_specific_fault_ends_unless_a_root_was_met_first_or_tied() {
    let start = Instant::now();
    let t = start + Duration::from_secs(1);
    let short = MetFault { fault: ToolFault::listing_incomplete(), cause: "short count".into(), met: start };
    let missing = |met| MetFault::new("python", "python -m pytest", "not installed", "tool-missing", met);
    let before = missing(start);
    let tied = missing(t);
    let after = missing(t + Duration::from_secs(1));
    for (case, met, root_at, expected) in [
        ("specific after short", vec![&short, &tied, &after], None, Some(&tied)),
        ("short alone", vec![&short], None, Some(&short)),
        ("root between short and specific", vec![&short, &after], Some(t), None),
        ("specific before root", vec![&before], Some(t), Some(&before)),
        ("root wins tie", vec![&tied], Some(t), None),
    ] {
        assert_eq!(ending_fault(&met, root_at), expected, "{case}");
    }
}
