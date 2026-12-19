pub(crate) fn build_stop(fatal: &str, messages: &[String]) -> String {
    let body = fatal.strip_prefix("1:").map_or_else(|| messages.join("\n"), str::to_owned);
    format!("1:a runner's build failed, so cjin init wrote nothing:\n{body}")
}
