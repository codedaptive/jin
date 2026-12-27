#[test]
fn missing_target_directory_is_internal() {
    let met = super::target_directory(&serde_json::json!({})).unwrap_err();
    assert_eq!(met.fault, cjin_cases::ToolFault::new("internal", "the tests run by their own tool, without Jin"));
    assert_eq!(met.cause, "missing target directory");
}
