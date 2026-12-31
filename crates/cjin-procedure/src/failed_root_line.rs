pub(crate) fn failed_root_line(id: &str, level: &str, source: &str, said: &str) -> String {
    let text = said.split_once(':')
        .filter(|(code, _)| !code.is_empty() && code.bytes().all(|b| b.is_ascii_digit()))
        .map_or(said, |(_, rest)| rest);
    format!(
        "{id} {level}: not yet known: Cargo could not list the tests of {source} ({}). cjin prove meets it as a failed \
         listing: run cjin prove.",
        text.trim().lines().next().unwrap_or_default().trim_end()
    )
}
