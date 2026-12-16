//! A test file whose only edit is its declaration line (rulings 75 and 83).
use crate::World;
use std::collections::BTreeMap;

/// The files of `edits` (each a file with its state before and now, as `FileStates` writes them) that went from the
/// one to the other by their declaration line alone (ruling 75): the line added, or given another level, among the
/// first lines of the file before any code, and every other byte the same. Such a file is not a new or changed test
/// file, so committing declarations selects nothing. Only `edits` are looked at, and the caller passes only the test
/// files that differ (ruling 83); the earlier bytes of all of them are read from git at once, and so are the bytes now
/// of those the worktree leaves out; the others are read from disk. A file is left out whenever either state cannot be
/// read, it is new or gone, or its mode changed.
/// Each is given with whether its declaration names another level now: its tests moved from one level to another,
/// which a receipt holding them must see (k12 review), and the level they moved to must pick (k13 review).
pub(crate) fn declaration_edits(world: &World, edits: &[(String, String, String)]) -> BTreeMap<String, bool> {
    let edits: Vec<(&String, &str, &str)> = edits.iter().filter_map(|(file, before, now)| {
        let (old_id, old_mark) = split(before);
        let (new_id, new_mark) = split(now);
        (!old_id.is_empty() && !new_id.is_empty() && old_mark == new_mark && old_id != new_id).then_some((file, old_id, new_id))
    }).collect();
    if edits.is_empty() {
        return BTreeMap::new();
    }
    let mut on_disk: BTreeMap<&String, Vec<u8>> = BTreeMap::new();
    let mut ids: Vec<String> = Vec::new();
    for (file, old_id, new_id) in &edits {
        ids.push(old_id.to_string());
        match std::fs::read(world.top.join(file.as_str())) {
            Ok(bytes) => {
                on_disk.insert(file, bytes);
            }
            Err(_) => ids.push(new_id.to_string()),
        }
    }
    let blobs = world.repo.blobs(world.top, &ids);
    edits.into_iter().filter_map(|(file, old_id, new_id)| {
        let new = on_disk.get(file).or_else(|| blobs.get(new_id))?;
        let old = blobs.get(old_id)?;
        if only_declaration(old, new, false) {
            Some((file.clone(), false))
        } else {
            only_declaration(old, new, true).then(|| (file.clone(), true))
        }
    }).collect()
}

/// Whether `new` is `old` with a declaration line added or (with `relevel`) its level changed, and nothing else: with
/// the declaration line of each (`header_declaration`) taken out whole, line end included, the two are the same bytes.
/// A declaration anywhere else (inside a multiline literal, after code) is not one.
pub(crate) fn only_declaration(old: &[u8], new: &[u8], relevel: bool) -> bool {
    let Some(at) = header_declaration(new) else { return false };
    let stripped = [&new[..at.0], &new[at.1..]].concat();
    if old == stripped.as_slice() {
        return true;
    }
    header_declaration(old).is_some_and(|was| {
        let same = old[was.0..was.1].split(|b| b.is_ascii_whitespace()).filter(|w| !w.is_empty())
            .eq(new[at.0..at.1].split(|b| b.is_ascii_whitespace()).filter(|w| !w.is_empty()));
        (relevel || same) && [&old[..was.0], &old[was.1..]].concat() == stripped
    })
}

/// The byte range, line end included, of the declaration line among the first lines of `bytes`: those before any
/// code, each blank or a line comment (`//`, or `#` that does not open an attribute such as `#![cfg(unix)]`).
pub(crate) fn header_declaration(bytes: &[u8]) -> Option<(usize, usize)> {
    let mut start = 0;
    while start < bytes.len() {
        let end = bytes[start..].iter().position(|b| *b == b'\n').map_or(bytes.len(), |n| start + n + 1);
        let line = std::str::from_utf8(&bytes[start..end]).ok()?.trim();
        if is_declaration(line) {
            return Some((start, end));
        }
        if !(line.is_empty() || is_line_comment(line)) {
            return None;
        }
        start = end;
    }
    None
}

/// The levels the files of `states` (each a file with a state as `FileStates` writes it) declared in those states, read
/// from git at once: None for a file that declared none, or whose bytes cannot be read.
pub(crate) fn declared_levels(world: &World, states: &BTreeMap<String, String>) -> BTreeMap<String, Option<String>> {
    let ids: Vec<String> = states.values().map(|state| split(state).0.to_string()).filter(|id| !id.is_empty()).collect();
    let blobs = world.repo.blobs(world.top, &ids);
    states.iter().map(|(file, state)| {
        let level = blobs.get(split(state).0).and_then(|bytes| {
            let (start, end) = header_declaration(bytes)?;
            let line = std::str::from_utf8(&bytes[start..end]).ok()?;
            line.split_whitespace().skip_while(|w| !w.ends_with("codechi:test")).nth(1).map(str::to_string)
        });
        (file.clone(), level)
    }).collect()
}

/// Whether the trimmed `line` is a line comment: `//`, or `#` not opening an attribute (`#[`, `#![`).
fn is_line_comment(line: &str) -> bool {
    line.starts_with("//") || (line.starts_with('#') && !line.starts_with("#[") && !line.starts_with("#!["))
}

/// A state's blob id and its mark (`+x`, `@`, `/`, or none); an absent file (`-`) has no id.
fn split(state: &str) -> (&str, &str) {
    let at = state.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(state.len());
    state.split_at(at)
}

/// Whether the trimmed `line` is a declaration: a line comment holding `codechi:test` and one word.
fn is_declaration(line: &str) -> bool {
    if !is_line_comment(line) {
        return false;
    }
    let rest = line.trim_start_matches('/').trim_start_matches('#').trim_start_matches('!');
    let Some(word) = rest.trim_start().strip_prefix("codechi:test") else { return false };
    word.starts_with(char::is_whitespace) && word.split_whitespace().count() == 1
}
