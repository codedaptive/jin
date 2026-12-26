pub(super) fn interpreter_note(image: &std::path::Path, ids: &[String], file: &str, per_case: &[String]) -> String {
    let note = format!("{} (inputs not known): results cover every tracked file for {}", image.display(), ids.join(", "));
    if file.ends_with('/') || per_case.iter().any(|name| name == file) {
        return note;
    }
    format!("{note}. To widen only the test that starts it, set [feedback] per_case = [{file:?}].")
}

#[cfg(test)]
#[path = "interpreter_note_tests.rs"]
mod tests;
