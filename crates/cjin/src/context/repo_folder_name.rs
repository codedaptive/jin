pub(crate) fn repo_folder_name(id: &str, windows: bool) -> &str {
    if windows { id.get(..12).unwrap_or(id) } else { id }
}
