pub(crate) fn build_stop(fatal: &str) -> Option<String> {
    fatal.strip_prefix("1:").map(|body| format!("1:cjin init stopped and wrote nothing:\n{body}"))
}
