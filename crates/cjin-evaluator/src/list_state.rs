use super::{child_rel::child_rel, error_state::error_state, has_tracked::has_tracked, Evaluator};
use read_regular::PathShape;
use cjin_rows::{written_name, Row, RowSource, ABSENT, LIST, STAT, UNREADABLE};
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn members(dir: &Path) -> Result<BTreeSet<String>, String> {
    if super::unlistable_kind::unlistable_kind(dir) {
        return Err(UNREADABLE.to_owned());
    }
    let entries = std::fs::read_dir(dir).map_err(|e| error_state(&e))?;
    Ok(entries.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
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
        let key = dir.trim_end_matches('/');
        let disk;
        let names = if let Some(tree) = self.commit.as_ref().or(self.visible.as_ref()) {
            if self.commit.is_none() && super::denied_now::denied_now(LIST, &self.top.join(dir)) {
                return UNREADABLE.to_owned();
            }
            tree.members.get(key)
        } else {
            disk = match members(&self.top.join(dir)) {
                Err(state) if state == UNREADABLE => return UNREADABLE.to_owned(),
                listed => listed.ok(),
            };
            disk.as_ref()
        };
        let digest = names.map_or_else(|| ABSENT.to_owned(), |names| self.filtered_digest(key, names, excluded));
        format!("{digest}/{excluded}")
    }

    fn filtered_digest(&self, key: &str, names: &BTreeSet<String>, excluded: &str) -> String {
        let omit: BTreeSet<_> = excluded.split('/').filter(|name| {
            self.commit.is_none() && !has_tracked(&child_rel(key, name), &self.tracked)
        }).collect();
        let mut kept = names.iter().filter(|name| {
            let child = child_rel(key, name);
            let folder = match self.commit.as_ref().or(self.visible.as_ref()) {
                Some(tree) => tree.is_folder(&child),
                None => read_regular::shape(&self.top.join(&child)) == PathShape::Directory,
            };
            !self.passes_over(&child, folder) && !omit.contains(name.as_str())
        }).peekable();
        if kept.peek().is_none() && key != "." && self.visible.is_some() {
            ABSENT.to_owned()
        } else {
            cjin_tree::names_hash(kept.map(|name| (name.as_str(), None)))
        }
    }
}

#[cfg(all(test, unix))]
#[path = "list_state_tests.rs"]
mod list_state_tests;
