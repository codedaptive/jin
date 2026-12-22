pub(crate) fn state_of_mode(mode: &str, id: &str) -> String {
    match mode {
        "100755" => format!("{id}+x"),
        "120000" => format!("{id}@"),
        "160000" => format!("{id}/"),
        _ => id.to_string(),
    }
}
