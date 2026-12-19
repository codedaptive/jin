pub(crate) fn exit4_message(first: Option<String>, stop_line: Option<String>, last: String) -> String {
    first.into_iter().chain(stop_line).chain([last]).collect::<Vec<_>>().join("\n")
}
