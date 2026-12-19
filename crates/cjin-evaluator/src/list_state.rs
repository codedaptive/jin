use super::{has_tracked::has_tracked, unreadable::unreadable, Evaluator};
use cjin_rows::{Row, RowSource, ABSENT, LIST, STAT};
use std::collections::BTreeSet;
use std::path::Path;

fn members(dir: &Path) -> std::io::Result<BTreeSet<String>> {
    std::fs::read_dir(dir)?.map(|entry| entry.map(|e| e.file_name().to_string_lossy().into_owned())).collect()
}

fn listing_error(error: std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::PermissionDenied => unreadable(),
        _ => ABSENT.to_owned(),
    }
}

pub(super) fn list_state(dir: &Path) -> String {
    members(dir).map_or_else(listing_error, |names| cjin_tree::listing_hash(names.iter()))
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

    pub(super) fn filtered_listing(&self, dir: &str, excluded: &str) -> String {
        let key = if dir == "." { "" } else { dir.trim_end_matches('/') };
        let disk;
        let names = if let Some(tree) = self.commit.as_ref().or(self.visible.as_ref()) {
            tree.members.get(key)
        } else {
            disk = match members(&self.top.join(dir)) {
                Ok(names) => names,
                Err(e) => return format!("{}/{excluded}", listing_error(e)),
            };
            Some(&disk)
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
