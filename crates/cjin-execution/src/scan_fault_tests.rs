use super::scan_fault;
use cjin_tracer::Traced;

#[test]
fn scan_fault_names_the_program_and_any_interruption() {
    for (code, why, expected) in [
        (None, "stopped", "python (stopped before pytest could finish recording: incomplete pytest scans)"),
        (None, "", "python (incomplete pytest scans)"),
        (Some(1), "failed", "python (incomplete pytest scans)"),
    ] {
        let run = Traced { code, why: why.into(), ..Default::default() };
        assert_eq!(scan_fault("python", &run, "incomplete pytest scans"), expected, "{code:?} {why}");
    }
}
