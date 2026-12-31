use super::{build_cargo::harness_kind, cargo_graph::dependencies, compilation::Compilation, key::key, Cargo};
use super::root_reads::RootReads;
use cjin_rows::Row;
use crate::cargo_path;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// What a unit links: the stored build reads of the libraries and build scripts it uses, and the packages (by cargo's
/// id) whose library it links, None when nothing tells (an untraced build).
pub(super) type Linked = (Vec<Row>, Option<BTreeSet<String>>);

impl Cargo<'_> {
    pub(super) fn linked(&self, meta: &Value, message: &Value, units: &[Compilation], dev: bool) -> Result<Linked, String> {
        let Some(store) = self.reads else { return Ok((Vec::new(), None)) };
        let own = message["package_id"].as_str().unwrap_or_default();
        let reached = dependencies(meta, &serde_json::json!({ "id": own }), dev);
        let top = self.ctx.evaluator.top();
        let target = Path::new(meta["target_directory"].as_str().ok_or("cargo metadata omitted target_directory")?);
        let roots = library_roots(meta, &reached)?;
        let paths: BTreeSet<PathBuf> = roots.values().cloned().collect();
        let mut reads = RootReads::new(top, cargo_path(top, plain_path::canonical)?, target, &paths, self.ctx.tracked,
            &|p| Ok(plain_path::key_or_named(p, crate::path_missing).0));
        let build_reads = |unit: &Compilation| -> Result<_, String> {
            Ok(self.store.build_reads(store, &key(&unit.message, top, target)?, &unit.hash))
        };
        let unit = units.iter().find(|u| u.message == *message).ok_or("no Cargo compilation for this output")?;
        let Some(inputs) = build_reads(unit)? else { return Ok((Vec::new(), None)) };
        reads.add(&inputs)?;
        let mut rows = Vec::new();
        let mut take = |package: &str, scripts: bool, reads: &mut RootReads<'_>| -> Result<bool, String> {
            let script = |u: &Compilation| u.message["target"]["kind"].as_array().into_iter().flatten().any(|k| k == "custom-build");
            for other in units.iter().filter(|u| u.message["package_id"] == package && !u.message["executable"].is_string()) {
                if !scripts || script(other) {
                    let Some(found) = build_reads(other)? else { return Ok(false) };
                    reads.add(&found)?;
                    rows.extend(found);
                }
            }
            Ok(true)
        };
        if !take(own, true, &mut reads)? { return Ok((Vec::new(), None)); }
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
                if !take(&id, false, &mut reads)? { return Ok((Vec::new(), None)); }
                links.insert(id);
            }
        }
        rows.sort();
        rows.dedup();
        Ok((rows, Some(links)))
    }
}

fn library_roots(meta: &Value, reached: &BTreeSet<String>) -> Result<BTreeMap<String, PathBuf>, String> {
    let mut roots = BTreeMap::new();
    for package in meta["packages"].as_array().into_iter().flatten().filter(|p| p["source"].is_null()) {
        let Some(id) = package["id"].as_str().filter(|id| reached.contains(*id)) else { continue };
        let library = package["targets"].as_array().into_iter().flatten()
            .find(|t| t["kind"].as_array().is_some_and(|k| k.iter().any(|k| k != "bin" && k != "example" && k != "test" && k != "bench" && k != "custom-build")));
        if let Some(source) = library.and_then(|t| t["src_path"].as_str()) {
            roots.insert(id.to_string(), cargo_path(Path::new(source), plain_path::key)?);
        }
    }
    Ok(roots)
}

#[cfg(test)]
#[path = "links_tests.rs"]
mod tests;
