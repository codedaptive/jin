pub(crate) fn folder_reason(folder: &str, changed: usize) -> String {
    let action = if changed == 1 { "file lies" } else { "files lie" };
    format!("it is built from the files of {folder}, and {changed} changed {action} under it")
}
