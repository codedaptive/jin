//! `collapse_folders`: a learning run's left-out files, a folder read whole named once as the folder.

use std::collections::BTreeSet;

use checks::folder_prefixes;

/// `files` sorted, each replaced by its highest folder (never the repository's top) all of whose `tracked` files are
/// in `files`, each name once (spec s8: a folder whose every tracked file was read is named as the folder).
pub(crate) fn collapse_folders(files: &BTreeSet<String>, tracked: &BTreeSet<String>) -> Vec<String> {
    let named: BTreeSet<String> = files
        .iter()
        .map(|file| {
            folder_prefixes(file)
                .filter(|folder| folder.len() < file.len())
                .find(|folder| all_in(folder, files, tracked))
                .map_or_else(|| file.clone(), str::to_owned)
        })
        .collect();
    named.into_iter().collect()
}

/// Whether every tracked file under `folder` is in `files`.
fn all_in(folder: &str, files: &BTreeSet<String>, tracked: &BTreeSet<String>) -> bool {
    let prefix = format!("{folder}/");
    tracked
        .range(prefix.clone()..)
        .take_while(|path| path.starts_with(&prefix))
        .all(|path| files.contains(path))
}
