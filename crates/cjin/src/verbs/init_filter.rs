//! A short filter naming the test files a question counts (ruling 70): file-name patterns where they name no other
//! file, so one call answers a question however many test files there are.
use std::collections::{BTreeMap, BTreeSet};

/// The parts of a filter that match every file of `wanted` and no file of `others` (the files that are not test files;
/// a question names files of these, and Ting counts a named file it matches as found and walks no further from it).
/// For each wanted file, the first of these that matches no other file: a pattern on its name's last word
/// (`*_tests.rs`, `*Tests.swift`), on its first (`test_*.py`), its whole name (at any depth), else its path.
pub(crate) fn name_filter(wanted: &BTreeSet<&String>, others: &[String]) -> Vec<String> {
    let names: BTreeSet<&str> = others.iter().map(|f| base(f)).collect();
    let mut free: BTreeMap<String, bool> = BTreeMap::new();
    let mut parts: BTreeSet<String> = BTreeSet::new();
    for file in wanted {
        if parts.iter().any(|part| matches(part, file)) {
            continue;
        }
        let name = base(file);
        let chosen = shapes(name).into_iter().find(|shape| {
            *free.entry(shape.clone()).or_insert_with(|| !names.iter().any(|other| wild(shape, other)))
        });
        parts.insert(chosen.unwrap_or_else(|| file.to_string()));
    }
    parts.into_iter().collect()
}

/// Whether filter part `part` matches `path`: a name pattern its last part, a path its whole trailing parts.
pub(crate) fn matches(part: &str, path: &str) -> bool {
    if part.contains('/') {
        path == part || path.strip_suffix(part).is_some_and(|head| head.ends_with('/'))
    } else {
        wild(part, base(path))
    }
}

fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The name patterns to try for file name `name`, narrowest last.
fn shapes(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(at) = name.rfind('_').filter(|at| *at > 0) {
        out.push(format!("*{}", &name[at..]));
    }
    if let (Some(at), Some(dot)) = (name.find('_').filter(|at| *at > 0), name.rfind('.')) {
        if dot > at + 1 {
            out.push(format!("{}*{}", &name[..=at], &name[dot..]));
        }
    }
    let chars: Vec<(usize, char)> = name.char_indices().collect();
    if let Some(at) = (1..chars.len()).rev().map(|i| chars[i]).find(|(i, c)| c.is_uppercase() && *i > 0
        && name[..*i].chars().last().is_some_and(|p| p.is_lowercase() || p.is_ascii_digit())).map(|(i, _)| i) {
        out.push(format!("*{}", &name[at..]));
    }
    out.push(name.to_string());
    out
}

/// Whether `pattern` (at most one `*`) matches `name` whole.
fn wild(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == name,
        Some((head, tail)) => name.len() >= head.len() + tail.len() && name.starts_with(head) && name.ends_with(tail),
    }
}
