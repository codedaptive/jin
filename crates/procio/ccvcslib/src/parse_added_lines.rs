//! `parse_added_lines`: the lines each file gained, read from the output of `git diff -U0`.

use super::parse_hunk_header::parse_hunk_header;
use super::path_from_bytes::path_from_bytes;
use super::unquote_c_path::unquote_c_path;
use super::{AddedLines, LineRange, VcsError};
use std::collections::BTreeMap;

/// The lines each file gained, read from the stdout of
/// `git diff -U0 --no-color --no-renames --no-ext-diff --no-prefix --no-relative --no-textconv <base> -- [paths]`, sorted by
/// path. Runs are line numbers in the new file, counted from 1, in file order. Each `+++` line names a file and
/// lists it, so a file whose hunks only remove lines is listed with no runs. A deleted file (`+++ /dev/null`) and
/// files git prints with no `+++` line (binary, mode-only, new and empty) are absent. Failed when the output is
/// malformed (a bad hunk header, a bad quoted path, or a hunk body cut short) or a path is not one
/// (`path_from_bytes`).
pub(crate) fn parse_added_lines(diff: &[u8]) -> Result<Vec<AddedLines>, VcsError> {
    let files = read_files(diff).ok_or_else(|| VcsError::Failed("diff output not readable".to_string()))?;
    let mut listed = files
        .into_iter()
        .map(|(name, lines)| Ok(AddedLines { path: path_from_bytes(&name)?, lines }))
        .collect::<Result<Vec<_>, VcsError>>()?;
    listed.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(listed)
}

/// Each file's raw name and its runs, or None when the output is malformed.
fn read_files(diff: &[u8]) -> Option<BTreeMap<Vec<u8>, Vec<LineRange>>> {
    let mut files: BTreeMap<Vec<u8>, Vec<LineRange>> = BTreeMap::new();
    let mut current: Option<Vec<u8>> = None;
    let mut lines = diff.split(|byte| *byte == b'\n');
    while let Some(line) = lines.next() {
        if let Some(name) = line.strip_prefix(b"+++ ") {
            current = file_name(name)?;
            if let Some(name) = &current {
                files.entry(name.clone()).or_default();
            }
        } else if line.starts_with(b"@@ ") {
            let (old_count, start, new_count) = parse_hunk_header(line)?;
            if let Some(runs) = current.as_ref().and_then(|name| files.get_mut(name)).filter(|_| new_count > 0) {
                runs.push(LineRange { start, end: start.checked_add(new_count)? });
            }
            skip_body(&mut lines, old_count.checked_add(new_count)?)?;
        }
    }
    Some(files)
}

/// The name on a `+++ ` line: `Some(None)` for `/dev/null` (a deleted file), `None` for a bad quoted name. Git
/// appends a tab to a name that contains a space, so one trailing tab is dropped. With `--no-prefix` the name
/// carries no `b/`.
fn file_name(name: &[u8]) -> Option<Option<Vec<u8>>> {
    let name = name.strip_suffix(b"\t").unwrap_or(name);
    if name == b"/dev/null" {
        return Some(None);
    }
    if name.starts_with(b"\"") {
        return unquote_c_path(name).map(Some);
    }
    Some(Some(name.to_vec()))
}

/// Steps past a hunk's `count` body lines without reading them as headers: an added line can itself read
/// `+++ x` or `@@ `. A `\ No newline at end of file` line is not a body line. With `-U0` every body line starts
/// `+` or `-`, so an empty line (the end of the input) means the body was cut short: `None`.
fn skip_body<'a>(lines: &mut impl Iterator<Item = &'a [u8]>, count: u32) -> Option<()> {
    let mut left = count;
    while left > 0 {
        let line = lines.next().filter(|line| !line.is_empty())?;
        if !line.starts_with(b"\\") {
            left -= 1;
        }
    }
    Some(())
}
