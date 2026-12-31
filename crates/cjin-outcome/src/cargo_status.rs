pub(crate) fn cargo_status(status: &str) -> Option<&'static str> {
    match status {
        "ok" => Some("pass"),
        "FAILED" => Some("fail"),
        "ignored" => Some("skipped"),
        _ if status.starts_with("ignored, ") => Some("skipped"),
        _ => None,
    }
}
