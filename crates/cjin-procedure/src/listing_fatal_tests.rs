// codechi:test zut
use crate::listing_fatal::listing_fatal;
use cjin_report::Report;

#[test]
fn a_repository_failure_is_handed_back_and_a_tool_fault_is_reported() {
    let stopped = "4:a listing was stopped at the 360 s deadline, with every process it started.\ntool fault: listing-timeout; slower path: a longer [limits] build";
    let mut wrong = Vec::new();
    for (name, prior, fatal, expected, expected_faults, expected_refusal) in [
        ("no fatal", None, None, None, vec![], None),
        ("does not compile", None, Some("1:a does not compile"), Some("1:a does not compile"), vec![], None),
        (
            "tool fault", None, Some(stopped), None, vec!["listing-timeout"],
            Some("a listing was stopped at the 360 s deadline, with every process it started.\ntool fault: listing-timeout; slower path: a longer [limits] build"),
        ),
        (
            "tool fault after a refusal", Some("earlier"), Some(stopped), None, vec!["listing-timeout"],
            Some("earlier\na listing was stopped at the 360 s deadline, with every process it started.\ntool fault: listing-timeout; slower path: a longer [limits] build"),
        ),
    ] {
        let mut report = Report { refusal: prior.map(String::from), ..Report::default() };
        let gone = listing_fatal(fatal.map(String::from), &mut report);
        let faults: Vec<&str> = report.faults.iter().map(|fault| fault.reason.as_str()).collect();
        if gone.as_deref() != expected || faults != expected_faults || report.refusal.as_deref() != expected_refusal {
            wrong.push(format!("{name}: returned {gone:?}, faults {faults:?}, refusal {:?}", report.refusal));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
