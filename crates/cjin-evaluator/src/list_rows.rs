use super::{child_rel::child_rel, Evaluator};
use super::folder_entries::folder_entries;
use cjin_rows::{written_name, RowSource};
use read_regular::{shape, PathShape};
use std::collections::HashMap;
use std::io;
use std::path::PathBuf;

impl Evaluator {
    pub(super) fn walk_listing(
        &self, root: &str, keep_going: &dyn Fn() -> bool, mut visit: impl FnMut(&str, bool),
        mut links: Option<&mut Vec<(PathBuf, PathBuf)>>,
    ) {
        let rel = written_name(root.trim_end_matches('/')).to_owned();
        let expected = self.real_top.as_ref().unwrap_or(&self.top).join(&rel);
        let mut pending = vec![(rel, expected, Vec::new())];
        let mut cache = HashMap::new();
        while let Some((rel, expected, mut chain)) = pending.pop().filter(|_| keep_going()) {
            let path = self.top.join(&rel);
            if self.private(&path) {
                continue;
            }
            let Ok(folder) = plain_path::canonical(&path, |_| false) else {
                visit(&rel, false);
                continue;
            };
            if chain.contains(&folder) {
                continue;
            }
            let listed = cache.entry(folder.clone()).or_insert_with(|| {
                directories(folder_entries(&path), keep_going, |name| {
                    (shape(&path.join(&name)) == PathShape::Directory).then_some(name)
                })
            });
            visit(&rel, listed.as_ref().is_some_and(|(_, failed)| *failed));
            let Some((children, _)) = listed else { continue };
            if let Some(out) = links.as_mut().filter(|_| folder != expected) {
                out.push((plain_path::plain(&path), folder.clone()));
            }
            chain.push(folder.clone());
            for name in children.iter().take_while(|_| keep_going()) {
                let child = child_rel(&rel, name);
                if !self.passes_over(&child, true) {
                    pending.push((child, folder.join(name), chain.clone()));
                }
            }
        }
    }
}

fn directories<T>(
    entries: io::Result<impl IntoIterator<Item = io::Result<T>>>,
    keep_going: &dyn Fn() -> bool, directory_name: impl Fn(T) -> Option<String>,
) -> Option<(Vec<String>, bool)> {
    let mut children = Vec::new();
    let mut failed = false;
    for entry in entries.ok()? {
        if !keep_going() {
            return None;
        }
        match entry {
            Ok(entry) => children.extend(directory_name(entry)),
            Err(_) => failed = true,
        }
    }
    Some((children, failed))
}

#[cfg(test)]
#[path = "list_rows_tests.rs"]
mod list_rows_tests;
