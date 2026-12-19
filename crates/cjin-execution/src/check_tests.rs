// codechi:test zut
use super::*;
use cjin_rows::Row;

#[test]
fn observations_keep_results_and_carry_tracer_faults() {
    let id = "p:test";
    let unseen = "child (ReadLost)";
    assert_eq!(cjin_tracer::accepted_unseen(unseen), None);
    for (label, entries, edited, refusal) in [
        ("nothing", vec![], None, None),
        ("edited", vec![], Some("src/x.py"), None),
        ("unseen", vec![unseen], None, None),
        ("untracked and unseen", vec![unseen], None, Some("r".to_owned())),
    ] {
        let snapshot = vec![Row::new("wt", "src/x.py", "fixed")];
        let result = observations(id, &entries, None, edited, refusal, || snapshot.clone());
        match label {
            "nothing" => assert!(matches!(&result, Ok(None)), "{label}: {result:?}"),
            "edited" => assert!(matches!(&result, Err(RunError::Pending {
                tree_changed: true, tracer_fault: false, retry_on_change: Some(rows), message, ..
            }) if rows == &snapshot && message == &cjin_rows::changed_while("src/x.py", id)), "{label}: {result:?}"),
            "unseen" => assert!(matches!(&result, Ok(Some(fault)) if fault.contains(unseen)), "{label}: {result:?}"),
            "untracked and unseen" => assert!(matches!(&result, Err(RunError::Pending {
                tracer_fault: false, fault: Some(fault), retry_on_change: None, message, ..
            }) if message == "r" && fault.contains(unseen)), "{label}: {result:?}"),
            _ => unreachable!(),
        }
    }
}
