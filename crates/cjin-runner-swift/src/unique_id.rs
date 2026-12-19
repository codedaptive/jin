use std::time::SystemTime;

pub(crate) fn unique_id() -> String {
    let elapsed = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    format!("{}-{}", std::process::id(), elapsed.as_nanos())
}
