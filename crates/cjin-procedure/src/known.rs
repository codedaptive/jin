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
    /// root's own, or one narrowed to a folder or file between the root and it), what the listings say of it. A file no
    /// stored listing covers is left out: whether the runner lists tests in it is not yet known. Nothing is listed or
    /// built; each source's stored listings are read once.
    pub(crate) fn known(&self, files: &BTreeSet<String>) -> Result<BTreeMap<String, Known>, String> {
        let mut out = BTreeMap::new();
        let mut stored: BTreeMap<String, Option<Vec<String>>> = BTreeMap::new();
        let mut placed: BTreeMap<String, String> = BTreeMap::new();
        for runner in &self.world.config.runners {
            let kind = self.world.runners.runner(&runner.kind);
            for root in &runner.roots {
                for file in files.iter().filter(|f| within(std::slice::from_ref(&root.path), f)) {
                    for path in between(&root.path, file) {
                        let source = format!("{}:{path}", runner.name);
                        if !stored.contains_key(&source) {
                            let found = self.world.store.inventories_of(&source).map_err(|e| format!("4:{e}"))?;
                            let ids = (!found.is_empty()).then(|| found.into_iter().flat_map(|i| i.tests).collect());
                            stored.insert(source.clone(), ids);
                        }
                        let Some(ids) = &stored[&source] else { continue };
                        let mut said = out.get(file).copied().unwrap_or(Known::NoTest);
                        for id in ids {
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

