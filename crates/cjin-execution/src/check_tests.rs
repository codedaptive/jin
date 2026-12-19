// codechi:test zut
use super::*;

#[test]
fn observations_keep_results_and_carry_tracer_faults() {
    let id = "p:test";
    for (label, scans, edited, refusal) in [
        ("nothing", None, None, None),
        ("edited", None, Some("src/x.py"), None),
        ("scan", Some("scan error".into()), None, None),
        ("untracked and scan", Some("scan error".into()), None, Some("r".to_owned())),
    ] {
        let result = observations(id, scans, edited, refusal);
        match label {
            "nothing" => assert!(matches!(&result, Ok(None)), "{label}: {result:?}"),
            "edited" => assert!(matches!(&result, Err(RunError::Pending {
                tree_changed: true, tracer_fault: false, retry_on_change: None, message, ..
            }) if message == &cjin_rows::changed_while("src/x.py", id)), "{label}: {result:?}"),
            "scan" => assert!(matches!(&result, Ok(Some(fault)) if fault == "p:test: scan error."), "{label}: {result:?}"),
            "untracked and scan" => assert!(matches!(&result, Err(RunError::Pending {
                tracer_fault: false, fault: Some(fault), retry_on_change: None, message, ..
            }) if message == "r" && fault == "p:test: scan error."), "{label}: {result:?}"),
            _ => unreachable!(),
        }
    }
}
