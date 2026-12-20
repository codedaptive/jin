// codechi:test zut
use super::show_fault::show_fault;
use serde_json::json;

#[test]
fn show_fault_formats_each_failure_as_one_json_object() {
    let rows = [
        (
            "usage",
            "4:show does not take --gaps.\ntool fault: usage; slower path: cjin show --help",
            json!({"kind": "fault", "fault": {"reason": "usage", "slower_path": "cjin show --help"}}),
        ),
        (
            "internal",
            "4:current folder: gone",
            json!({"kind": "fault", "fault": {"reason": "internal", "slower_path": "the tests run by their own tool, without Jin"}}),
        ),
    ];
    let mut failed = Vec::new();
    for (name, error, expected) in rows {
        if std::thread::spawn(move || {
            let output = show_fault(error);
            let body = output.strip_suffix('\n').expect("missing final newline");
            assert!(!body.ends_with('\n'), "more than one final newline");
            let actual: serde_json::Value = serde_json::from_str(body).expect("invalid JSON");
            assert_eq!(actual, expected);
        }).join().is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
