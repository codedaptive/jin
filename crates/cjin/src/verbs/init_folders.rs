//! Fewest folders covering a set of wanted files without matching any excluded file.
use std::collections::BTreeSet;

/// The fewest paths that name every file of `wanted` and no file of `others`: each wanted file's highest folder holding
/// no file of `others` (the file itself when its own folder holds one), none inside another.
pub(crate) fn folders<'a>(wanted: impl Iterator<Item = &'a String>, others: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut dirty: BTreeSet<&str> = BTreeSet::new();
    for file in others {
        let mut path = file.as_str();
        while let Some((up, _)) = path.rsplit_once('/') {
            if !dirty.insert(up) { break; }
            path = up;
        }
    }
    let mut named: BTreeSet<String> = BTreeSet::new();
    for file in wanted {
        let (mut best, mut path) = (file.as_str(), file.as_str());
        while let Some((up, _)) = path.rsplit_once('/') {
            if dirty.contains(up) { break; }
            best = up;
            path = up;
        }
        named.insert(best.to_string());
    }
    let mut out = Vec::new();
    let mut kept: BTreeSet<String> = BTreeSet::new();
    for path in named {
        let mut up = path.as_str();
        let mut inside = kept.contains(up);
        while let Some((folder, _)) = up.rsplit_once('/').filter(|_| !inside) {
            inside = kept.contains(folder);
            up = folder;
        }
        if !inside {
            kept.insert(path.clone());
            out.push(path);
        }
    }
    out
}
