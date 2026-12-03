//! glob_free_folder: the folder an `also` line can name for a path a cover glob cannot hold (spec s8).

/// The nearest folder above `path` (repository-relative, `/`-separated) whose path holds neither `*` nor `?`: the
/// longest of its `/`-prefixes, the path itself excluded, none of whose components `checks::is_cover_glob` names.
/// `.`, the repository's top, when there is none.
pub(crate) fn glob_free_folder(path: &str) -> String {
    let mut folders: Vec<&str> = path.split('/').collect();
    folders.pop();
    let clean = folders.iter().take_while(|c| !checks::is_cover_glob(c)).count();
    match clean {
        0 => ".".to_string(),
        n => folders[..n].join("/"),
    }
}
