use serde_json::Value;

pub(super) fn cargo_test_runs(target: &Value) -> bool {
    target["test"].as_bool() != Some(false)
}
