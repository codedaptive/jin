//! What a compiled program or test harness really links: the local packages whose library its compiler read.
use super::{build_cargo::harness_kind, cargo_graph::dependencies, compilation::Compilation, key::key, snapshot::resolved, Cargo};
use super::kept_reads::KeptReads;
use super::root_reads::RootReads;
use std::sync::Arc;
use cjin_rows::Row;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// What a unit links: the stored build reads of the libraries and build scripts it uses, and the packages (by cargo's
/// id) whose library it links, None when nothing tells (an untraced build).
pub(super) type Linked = (Vec<Row>, Option<BTreeSet<String>>);

impl Cargo<'_> {
    pub(super) fn linked(&self, meta: &Value, message: &Value, units: &[Compilation], dev: bool,
        unobserved: &BTreeSet<String>) -> Result<Linked, String> {
        let Some(store) = self.reads else { return Ok((Vec::new(), None)) };
        let own = message["package_id"].as_str().unwrap_or_default();
        let reached = dependencies(meta, &serde_json::json!({ "id": own }), dev);
        let top = self.ctx.evaluator.top();
        let target = Path::new(meta["target_directory"].as_str().ok_or("cargo metadata omitted target_directory")?);
        let roots = library_roots(meta, &reached);
        let paths: BTreeSet<PathBuf> = roots.values().cloned().collect();
        let mut reads = RootReads::new(top, target, &paths, self.ctx.tracked, &|p: &Path| resolved(p));
        let build_reads = |unit: &Compilation| -> Option<Arc<KeptReads>> {
            let identity = key(&unit.message, top, target);
            if unobserved.contains(&identity) {
                return Some(Arc::new(KeptReads::new(Vec::new())));
            }
            self.store.build_reads(store, &identity, &unit.hash)
        };
        let unit = units.iter().find(|u| u.message == *message).ok_or("no Cargo compilation for this output")?;
        let Some(inputs) = build_reads(unit) else { return Ok((Vec::new(), None)) };
        reads.add(&inputs);
        let mut rows = Vec::new();
        let mut take = |package: &str, scripts: bool, reads: &mut RootReads<'_>| -> Option<()> {
            let script = |u: &Compilation| u.message["target"]["kind"].as_array().into_iter().flatten().any(|k| k == "custom-build");
            for other in units.iter().filter(|u| u.message["package_id"] == package && !u.message["executable"].is_string()) {
                if !scripts || script(other) {
                    let found = build_reads(other)?;
                    reads.add(&found);
                    rows.extend_from_slice(&found);
                }
            }
            Some(())
        };
        let Some(()) = take(own, true, &mut reads) else { return Ok((Vec::new(), None)) };
        let own_library = harness_kind(&message["target"]) == Some("unit");
        let mut links = BTreeSet::new();
        loop {
            let found: Vec<String> = roots.iter()
                .filter(|(id, root)| !links.contains(*id) && !(own_library && *id == own) && reads.contains(root))
                .map(|(id, _)| id.clone()).collect();
            if found.is_empty() {
                break;
            }
            for id in found {
                let Some(()) = take(&id, false, &mut reads) else { return Ok((Vec::new(), None)) };
                links.insert(id);
            }
        }
        rows.sort();
        rows.dedup();
        Ok((rows, Some(links)))
    }
}

/// The root source of the library (or procedural macro) of each local package of `reached`, by cargo's id.
fn library_roots(meta: &Value, reached: &BTreeSet<String>) -> BTreeMap<String, PathBuf> {
    let mut roots = BTreeMap::new();
    for package in meta["packages"].as_array().into_iter().flatten().filter(|p| p["source"].is_null()) {
        let Some(id) = package["id"].as_str().filter(|id| reached.contains(*id)) else { continue };
        let library = package["targets"].as_array().into_iter().flatten()
            .find(|t| t["kind"].as_array().is_some_and(|k| k.iter().any(|k| k != "bin" && k != "example" && k != "test" && k != "bench" && k != "custom-build")));
        if let Some(source) = library.and_then(|t| t["src_path"].as_str()) {
            roots.insert(id.to_string(), resolved(Path::new(source)));
        }
    }
    roots
}

#[cfg(test)]
#[path = "links_tests.rs"]
mod tests;
