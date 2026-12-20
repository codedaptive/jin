pub(crate) fn call_notes(
    runners: impl IntoIterator<Item = Vec<String>>,
    protected: Option<String>,
) -> Vec<String> {
    let mut notes = Vec::new();
    for line in runners.into_iter().flatten().chain(protected) {
        if !notes.contains(&line) {
            notes.push(line);
        }
    }
    notes
}
