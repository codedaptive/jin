//! What the runners' stored listings say of the files declaring no level that a plan reaches (k13 review, item 1): a
//! plan lists nothing, so it judges such a file as a proof would only from a listing already made.
use crate::cases::{id_path, refuses_undeclared};
use crate::prove::Run;
use crate::scope::within;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

/// What the stored listings say of one file declaring no level.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Known {
    /// The runner lists tests in it that a proof refuses until it declares its level (ruling 31).
    Refused,
    /// The runner lists tests in it that run as tests inside product code (ruling 19), and none a proof refuses.
    Product,
    /// A listing that covers it names no test in it.
    NoTest,
}

impl Run<'_> {
    /// For each of `files` (in scope, declaring no level) that a stored listing of a runner root holding it covers (the
    /// root's own, or one narrowed to a folder or file between the root and it), what the listings say of it: the tests
    /// they name in it. That it holds no test is said only when a listing saw the file as it is now (its own state, or
    /// its folder's list of names, as stored): a file added or changed since is never taken for one holding none (k14
    /// review). Any other file is left out: whether the runner lists tests in it is not yet known. Nothing is listed or
    /// built; each source's stored listings are read once.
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
                            stored.insert(source.clone(), self.world.store.inventories_of(&source).map_err(|e| format!("4:{e}"))?);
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
                            said = if refuses_undeclared(&case, file, kind) { Known::Refused } else if said == Known::Refused { said } else { Known::Product };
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

