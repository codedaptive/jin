use super::{child_rel::child_rel, error_state::error_state, has_tracked::has_tracked, Evaluator};
use super::folder_entries::folder_entries;
use read_regular::PathShape;
use cjin_rows::{written_name, Row, RowSource, ABSENT, LIST, STAT, UNREADABLE};
use cjin_tree::stored_list_digest;
use std::collections::BTreeSet;
use std::io;
use std::path::Path;

pub(super) fn members(dir: &Path) -> Result<BTreeSet<String>, String> {
    folder_entries(dir).map_err(|error| error_state(&error))?
        .collect::<io::Result<_>>()
        .map_err(|_| UNREADABLE.to_owned())
}

pub(super) fn list_state(dir: &Path, passes_over: impl Fn(&str, bool) -> bool) -> String {
    match members(dir) {
        Ok(names) => cjin_tree::names_hash(names.iter()
            .filter(|name| !passes_over(name, read_regular::shape(&dir.join(name)) == PathShape::Directory))
            .map(|name| (name.as_str(), None))),
        Err(state) => state,
    }
}

impl Evaluator {
    pub(super) fn exclude_outputs(&self, rows: &mut [Row], outputs: &BTreeSet<String>) {
        if outputs.is_empty() {
            return;
        }
        for row in rows.iter_mut().filter(|r| r.kind == LIST) {
            let names: Vec<_> = outputs.iter().filter_map(|path| {
                let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
                (written_name(dir) == row.name && self.now(STAT, path).hash != ABSENT).then_some(name)
            }).collect();
            if !names.is_empty() {
                row.hash = self.filtered_listing(&row.name, &names.join("/"));
            }
        }
    }

    pub(super) fn filtered_listing(&self, dir: &str, excluded: &str) -> String {
        let omit = excluded.split('/').filter(|name| {
            self.commit.is_none() && !has_tracked(&child_rel(dir, name), &self.tracked)
        }).collect();
        let (digest, listed) = self.listing(dir, &omit);
        let git = self.commit.is_some() || self.visible.is_some();
        if digest == UNREADABLE || (digest == ABSENT && git && !listed) {
            return digest;
        }
        format!("{digest}/{excluded}")
    }

    pub(super) fn listing_digest(&self, dir: &str, omit: &BTreeSet<&str>) -> String {
        self.listing(dir, omit).0
    }

    fn listing(&self, dir: &str, omit: &BTreeSet<&str>) -> (String, bool) {
        let key = dir.trim_end_matches('/');
        let tree = self.commit.as_ref().or(self.visible.as_ref());
        let disk;
        let names = if let Some(tree) = tree {
            let path = self.top.join(dir);
            if self.commit.is_none() && super::denied_now::denied_now(LIST, &path) {
                return (UNREADABLE.to_owned(), false);
            }
            tree.members.get(key)
                .filter(|_| self.commit.is_some() || key == "." || read_regular::shape(&path) != PathShape::Absent)
        } else {
            disk = match members(&self.top.join(dir)) {
                Err(state) if state == UNREADABLE => return (state, false),
                listed => listed.ok(),
            };
            disk.as_ref()
        };
        let mut listed = false;
        let kept = names.map(|names| names.iter().filter_map(|name| {
            let child = child_rel(key, name);
            let folder = match tree {
                Some(tree) => tree.is_folder(&child),
                None => read_regular::shape(&self.top.join(&child)) == PathShape::Directory,
            };
            if self.passes_over(&child, folder) {
                return None;
            }
            listed = true;
            (!omit.contains(name.as_str())).then_some(name.as_str())
        }));
        let digest = stored_list_digest(key, tree.is_some(), kept);
        (digest, listed)
    }
}

#[cfg(all(test, unix))]
#[path = "list_state_tests.rs"]
mod list_state_tests;
