pub(crate) fn folder_reason(folder: &str, changed: usize) -> String {
    let clause = if changed == 1 { "changed file lies" } else { "changed files lie" };
    format!("it is built from the files of {folder}, and {changed} {clause} under it")
}
