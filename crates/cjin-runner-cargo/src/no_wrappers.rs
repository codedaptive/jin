use super::wrappers::WRAPPERS;

pub(super) fn no_wrappers() -> Vec<(String, String)> {
    WRAPPERS.iter().map(|key| (key.to_string(), String::new())).collect()
}
