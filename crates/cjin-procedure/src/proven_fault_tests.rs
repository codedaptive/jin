// codechi:test zut
use crate::proven_fault::proven_fault;
use cjin_report::Report;
use std::time::{Duration, Instant};

const GIT: &str = "4:git failed\ntool fault: git; slower path: run tests";
const TOLD: &str = "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept.";

#[test]
fn a_check_fault_is_returned_named_or_named_late() {
    let before = Instant::now();
    let met = before + Duration::from_secs(1);
    let after = met + Duration::from_secs(1);
    for (label, error, end, stop_line, expected, faults, late_faults) in [
        ("no end, no stop line", GIT, None, None, Err(GIT), vec![], vec![]),
        ("met before the end", GIT, Some(after), None, Err(GIT), vec![], vec![]),
        ("met at the end", GIT, Some(met), None, Ok(()), vec!["git"], vec!["git"]),
        ("met after the end", GIT, Some(before), None, Ok(()), vec!["git"], vec!["git"]),
        ("no end, a stop line", GIT, None, Some("stopped"), Ok(()), vec!["git"], vec![]),
        ("told, a stop line", TOLD, None, Some("stopped"), Ok(()), vec![], vec![]),
        ("told after the end, no stop line", TOLD, Some(before), None, Err(TOLD), vec![], vec![]),
        ("a failed build after the end, no stop line", "ting:1:build failed", Some(before), None, Err("ting:1:build failed"), vec![], vec![]),
    ] {
        let mut report = Report { stop_line: stop_line.map(String::from), ..Report::default() };
        let result = proven_fault(&mut report, error.to_owned(), met, end);
        assert_eq!(result, expected.map_err(String::from), "{label}");
        let named: Vec<&str> = report.faults.iter().map(|fault| fault.reason.as_str()).collect();
        assert_eq!(named, faults, "{label}");
        let late: Vec<&str> = report.late_faults.iter().map(|late| late.fault.reason.as_str()).collect();
        assert_eq!(late, late_faults, "{label}");
    }
}
