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

pub(super) fn stored_list_digest<'a>(
    key: &str, git: bool, names: Option<impl Iterator<Item = &'a str>>,
) -> String {
    let Some(names) = names else { return ABSENT.to_owned() };
    let mut kept = names.peekable();
    if git && key != "." && kept.peek().is_none() {
        return ABSENT.to_owned();
    }
    cjin_tree::names_hash(kept.map(|name| (name, None)))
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
        let digest = self.listing_digest(dir, &omit);
        if digest == UNREADABLE {
            return digest;
        }
        format!("{digest}/{excluded}")
    }

    pub(super) fn listing_digest(&self, dir: &str, omit: &BTreeSet<&str>) -> String {
        let key = dir.trim_end_matches('/');
        let tree = self.commit.as_ref().or(self.visible.as_ref());
        let disk;
        let names = if let Some(tree) = tree {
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
        let kept = names.map(|names| names.iter().filter_map(|name| {
            let child = child_rel(key, name);
            let folder = match tree {
                Some(tree) => tree.is_folder(&child),
                None => read_regular::shape(&self.top.join(&child)) == PathShape::Directory,
            };
            (!self.passes_over(&child, folder) && !omit.contains(name.as_str())).then_some(name.as_str())
        }));
        stored_list_digest(key, self.visible.is_some(), kept)
    }
}

#[cfg(all(test, unix))]
#[path = "list_state_tests.rs"]
mod list_state_tests;
