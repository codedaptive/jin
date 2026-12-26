use super::{error_state::error_state, has_tracked::has_tracked, Evaluator};
use cjin_rows::{Row, RowSource, ABSENT, LIST, STAT, UNREADABLE};
use read_regular::PathKind;
use std::collections::BTreeSet;
use std::path::Path;

fn members(dir: &Path) -> Result<BTreeSet<String>, String> {
    if matches!(read_regular::look(dir), PathKind::Special | PathKind::Regular { .. }) {
        return Err(UNREADABLE.to_owned());
    }
    let entries = std::fs::read_dir(dir).map_err(|e| error_state(&e))?;
    Ok(entries.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
}

pub(super) fn list_state(dir: &Path) -> String {
    match members(dir) {
        Ok(names) => cjin_tree::listing_hash(names.iter()),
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
                let (dir, name) = path.rsplit_once('/').unwrap_or((".", path));
                (dir == row.name && self.now(STAT, path).hash != ABSENT).then_some(name)
            }).collect();
            if !names.is_empty() {
                row.hash = self.filtered_listing(&row.name, &names.join("/"));
            }
        }
    }

    pub(super) fn filtered_listing(&self, dir: &str, excluded: &str) -> String {
        let key = if dir == "." { "" } else { dir.trim_end_matches('/') };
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
        let omit: BTreeSet<_> = excluded.split('/').filter(|name| {
            let path = if key.is_empty() { name.to_string() } else { format!("{key}/{name}") };
            self.commit.is_none() && !has_tracked(&path, &self.tracked)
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

#[cfg(all(test, unix))]
#[path = "list_state_tests.rs"]
mod list_state_tests;
