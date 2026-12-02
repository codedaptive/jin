use serde_json::json;

use super::RunScope;

#[test]
fn each_scope_is_written_by_its_contract_name_and_reads_back() {
    for (scope, name) in [
        (RunScope::Whole, "whole"),
        (RunScope::Failed, "failed"),
        (RunScope::NoCheckFile, "no check file"),
        (RunScope::Reproduce, "reproduce"),
        (RunScope::Reach, "reach"),
        (RunScope::Only, "only"),
    ] {
        assert_eq!(serde_json::to_value(scope).unwrap(), json!(name));
        assert_eq!(serde_json::from_value::<RunScope>(json!(name)).unwrap(), scope);
    }
}
