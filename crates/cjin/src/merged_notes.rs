pub(crate) fn merged_notes(per_runner: impl IntoIterator<Item = Vec<String>>) -> Vec<String> {
    let mut merged: Vec<String> = Vec::new();
    for note in per_runner.into_iter().flatten() {
        if !merged.contains(&note) {
            merged.push(note);
        }
    }
    merged
}
