//! `member_folders`: the folders a Cargo workspace's `members` name.

use crate::folder_file::folder_file;
use crate::{CoverError, EntryKind, RepoReader};

/// The folders, repository-relative (`.` the top), sorted and unique, that the workspace's `members` name, minus
/// `exclude`.
///
/// Each member is normalised (a leading `./` and trailing `/` removed; `.` or empty is the top) and split on `/`. A
/// segment holding `*` or `?` is a glob matched against the names of the folders in each folder reached so far; a
/// plain segment is appended without listing. A folder reached through a glob is kept only when its listing has an
/// entry named `Cargo.toml`, since a glob may match folders that are not packages; a plainly named member is kept as
/// named, and whoever reads it reports a missing `Cargo.toml`. Exclude entries are normalised the same way and are
/// plain paths: a folder is dropped when it is an exclude entry or lies under one. A member with a `..` segment is
/// unresolved, as outside the repository.
pub(crate) fn member_folders(
    reader: &dyn RepoReader,
    members: &[String],
    exclude: &[String],
) -> Result<Vec<String>, CoverError> {
    let exclude: Vec<String> = exclude.iter().map(|entry| normalise(entry)).collect();
    let mut found = Vec::new();
    for member in members {
        let path = normalise(member);
        if path.split('/').any(|segment| segment == "..") {
            return Err(CoverError::unresolved(format!(
                "the workspace member `{member}` is outside the repository: fix the members list, or write tensile.toml by hand"
            )));
        }
        found.extend(resolve(reader, &path)?);
    }
    found.retain(|folder| !exclude.iter().any(|entry| folder == entry || folder.starts_with(&format!("{entry}/"))));
    found.sort();
    found.dedup();
    Ok(found)
}

/// `path` with a leading `./` and trailing `/` removed; the top, `.`, when nothing is left.
///
/// Not `resolve_path`: that resolves a check file's path against the file's folder and reports a check-file
/// `ValueError` at a byte offset, while a workspace member has neither, and `member_folders` refuses its `..` rather
/// than folding it.
fn normalise(path: &str) -> String {
    let trimmed = path.trim_start_matches("./").trim_end_matches('/');
    if trimmed.is_empty() { ".".to_owned() } else { trimmed.to_owned() }
}

/// The folders one normalised member names; those reached through a glob are kept only when they hold a
/// `Cargo.toml`.
fn resolve(reader: &dyn RepoReader, path: &str) -> Result<Vec<String>, CoverError> {
    if path == "." {
        return Ok(vec![".".to_owned()]);
    }
    let mut reached = vec![(".".to_owned(), false)];
    for segment in path.split('/') {
        if !segment.contains(['*', '?']) {
            reached = reached.into_iter().map(|(folder, globbed)| (folder_file(&folder, segment), globbed)).collect();
            continue;
        }
        let pattern: Vec<char> = segment.chars().collect();
        let mut next = Vec::new();
        for (folder, _) in &reached {
            for entry in reader.list_folder(folder).map_err(CoverError::read_failure)? {
                if entry.kind == EntryKind::Folder && matches(&pattern, &entry.name.chars().collect::<Vec<_>>()) {
                    next.push((folder_file(folder, &entry.name), true));
                }
            }
        }
        reached = next;
    }
    let mut kept = Vec::new();
    for (folder, globbed) in reached {
        if globbed {
            let listing = reader.list_folder(&folder).map_err(CoverError::read_failure)?;
            if !listing.iter().any(|entry| entry.name == "Cargo.toml") {
                continue;
            }
        }
        kept.push(folder);
    }
    Ok(kept)
}

/// Whether `name` matches the glob `pattern`: `*` is any run of characters (so `**` is the same), `?` one character,
/// anything else itself.
fn matches(pattern: &[char], name: &[char]) -> bool {
    match pattern.split_first() {
        None => name.is_empty(),
        Some(('*', rest)) => (0..=name.len()).any(|skip| matches(rest, &name[skip..])),
        Some(('?', rest)) => !name.is_empty() && matches(rest, &name[1..]),
        Some((c, rest)) => name.first() == Some(c) && matches(rest, &name[1..]),
    }
}
