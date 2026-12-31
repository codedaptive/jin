use serde_json::Value;

pub(super) fn package_spec(package: &Value) -> Option<String> {
    Some(format!("{}@{}", package["name"].as_str()?, package["version"].as_str()?))
}
