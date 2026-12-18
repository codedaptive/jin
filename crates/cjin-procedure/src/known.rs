use crate::cases::id_path;
use crate::listed_as;
use crate::prove::Run;
use crate::scope::within;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Known {
    Refused,
    Product,
    NoTest,
}

impl Run<'_> {
    pub(crate) fn known(&self, files: &BTreeSet<String>) -> Result<BTreeMap<String, Known>, String> {
        let mut out = BTreeMap::new();
        let mut stored: BTreeMap<String, Vec<cjin_store::StoredInventory>> = BTreeMap::new();
        let mut placed: BTreeMap<String, String> = BTreeMap::new();
        let mut covered: BTreeSet<String> = BTreeSet::new();
        let current = |row: &cjin_rows::Row| self.world.rows.current(row);
        for runner in &self.world.config.runners {
            let kind = self.world.runners.runner(&runner.kind);
            for root in &runner.roots {
                for file in files.iter().filter(|f| within(std::slice::from_ref(&root.path), f)) {
                    let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
                    for path in between(&root.path, file) {
                        let source = format!("{}:{path}", runner.name);
                        if !stored.contains_key(&source) {
                            let mut inventories = self.world.store.inventories_of(&source).map_err(|e| format!("4:{e}"))?;
                            inventories.retain(|inv| cjin_discovery::answers(inv, &current, &|name| self.world.rows.tracked(name)));
                            stored.insert(source.clone(), inventories);
                        }
                        let found = &stored[&source];
                        if found.is_empty() {
                            continue;
                        }
                        if found.iter().flat_map(|i| &i.rows).any(|row| {
                            (row.kind == cjin_rows::WT && row.name == *file || row.kind == cjin_rows::LIST && row.name == folder) && current(row) == row.hash
                        }) {
                            covered.insert(file.clone());
                        }
                        let mut said = out.get(file).copied().unwrap_or(Known::NoTest);
                        for id in found.iter().flat_map(|i| &i.tests) {
                            let Some(case) = TestCase::parse(id, runner) else { continue };
                            if !within(&[id_path(&case)], file) {
                                continue;
                            }
                            if !placed.contains_key(id) {
                                placed.insert(id.clone(), kind.file_of(&case)?);
                            }
                            if placed[id] != *file {
                                continue;
                            }
                            if said != Known::Refused {
                                said = listed_as(&case, file, kind);
                            }
                        }
                        out.insert(file.clone(), said);
                    }
                }
            }
        }
        out.retain(|file, said| *said != Known::NoTest || covered.contains(file));
        Ok(out)
    }
}

/// The sources a listing of `file` may have been stored under inside runner root `root`: the root, each folder
/// between it and the file, and the file.
fn between(root: &str, file: &str) -> Vec<String> {
    let rest = if root.is_empty() { file } else { file.strip_prefix(root).map_or(file, |r| r.trim_start_matches('/')) };
    let mut out = vec![root.to_string()];
    let mut at = root.to_string();
    for part in rest.split('/').filter(|p| !p.is_empty()) {
        at = cjin_cases::path_join(&at, part);
        out.push(at.clone());
    }
    out
}

