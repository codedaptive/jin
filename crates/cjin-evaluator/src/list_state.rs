//! A folder's member names as one hash.
use super::Evaluator;
use cjin_rows::{Row, RowSource, ABSENT, LIST, STAT};
use std::collections::BTreeSet;
use std::path::Path;

/// Use the same sorted member names for ordinary listings and listings with outputs.
fn members(dir: &Path) -> Option<BTreeSet<String>> {
    Some(std::fs::read_dir(dir).ok()?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
}

pub(super) fn list_state(dir: &Path) -> String {
    members(dir).map_or_else(|| ABSENT.to_owned(), |names| cjin_tree::listing_hash(names.iter()))
}

impl Evaluator {
    /// A later proof must omit only this test's leftover members. A slash cannot
    /// occur in a member name, so the hash can carry the exact names after it.
    pub(super) fn exclude_outputs(&self, rows: &mut [Row], outputs: &BTreeSet<String>) {
        if outputs.is_empty() {
            return;
        }
        for row in rows.iter_mut().filter(|r| r.kind == LIST) {
            let names: Vec<_> = outputs.iter().filter_map(|path| {
                let (dir, name) = path.rsplit_once('/').unwrap_or((".", path));
                (dir == row.name && self.now(STAT, path).hash != ABSENT).then_some(name)
            }).collect();
            if !names.is_empty() {
                row.hash = self.filtered_listing(&row.name, &names.join("/"));
            }
        }
    }

    /// Every commit member is tracked. In a worktree, adding a former output
    /// to the index makes it count again, even if its bytes have not changed.
    pub(super) fn filtered_listing(&self, dir: &str, excluded: &str) -> String {
        let key = if dir == "." { "" } else { dir.trim_end_matches('/') };
        let disk;
        let names = if let Some(tree) = self.commit.as_ref().or(self.visible.as_ref()) {
            tree.members.get(key)
        } else {
            disk = members(&self.top.join(dir));
            disk.as_ref()
        };
        let omit: BTreeSet<_> = excluded.split('/').filter(|name| {
            let path = if key.is_empty() { name.to_string() } else { format!("{key}/{name}") };
            let prefix = format!("{path}/");
            self.commit.is_none() && !self.tracked.contains(&path)
                && !self.tracked.range(prefix.clone()..).next().is_some_and(|file| file.starts_with(&prefix))
        }).collect();
        let digest = names.map_or_else(|| ABSENT.to_owned(), |names| {
            let mut kept = names.iter().filter(|name| !omit.contains(name.as_str())).peekable();
            if kept.peek().is_none() && !key.is_empty() && self.visible.is_some() {
                ABSENT.to_owned()
            } else {
                cjin_tree::listing_hash(kept)
            }
        });
        format!("{digest}/{excluded}")
    }
}
