pub(super) fn diagnosis(lines: Vec<(String, String)>, error: String) -> String {
    if lines.is_empty() {
        error
    } else {
        format!("1:{}\n{error}", lines.into_iter().map(|(_, line)| line).collect::<Vec<_>>().join("\n"))
    }
}
