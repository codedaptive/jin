pub fn normal_path(path: &str) -> String {
    path.split(['/', '\\']).filter(|part| !part.is_empty() && *part != ".").collect::<Vec<_>>().join("/")
}

/// Whether `file` is `folder` or lies inside it, by whole path parts; the empty folder (the top) holds every file.
/// Both are written as `normal_path` writes them.
pub fn path_within(folder: &str, file: &str) -> bool {
    folder.is_empty() || file == folder || file.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}

/// `rest` inside `folder`, either written as `normal_path` writes it: `rest` alone when the folder is the top.
pub fn path_join(folder: &str, rest: &str) -> String {
    if folder.is_empty() { rest.to_string() } else { format!("{folder}/{rest}") }
}
