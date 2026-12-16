//! What a compiled program or test harness really links: the local packages whose library its compiler read.
use super::{build_cargo::harness_kind, cargo_graph::dependencies, compilation::{key, Compilation}, snapshot::resolved, Cargo};
use cjin_rows::Row;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// What a unit links: the stored build reads of the libraries and build scripts it uses, and the packages (by cargo's
/// id) whose library it links, None when nothing tells (an untraced build).
pub(super) type Linked = (Vec<Row>, Option<BTreeSet<String>>);

impl Cargo<'_> {
    /// What unit `message` (a program, example or test harness of this build, among `units`) links (the k13 review: never
    /// the union of its package's dependencies). A local package is linked when its library's root source is among what
    /// the compiler read for the unit or for what the unit links (a library's compile reads its root source, and rustc
    /// loads only the crates the unit uses, with theirs), each linked package followed through its build script too (its
    /// build dependencies). Its own package's build script runs for it whatever it links; a library's own test harness
    /// never links that library. Only the packages its package reaches count (`dev`: with its dev-dependencies). Without
    /// a build store nothing tells: no rows, and None.
    pub(super) fn linked(&self, meta: &Value, message: &Value, units: &[Compilation], dev: bool) -> Result<Linked, String> {
        let Some(store) = self.reads else { return Ok((Vec::new(), None)) };
        let own = message["package_id"].as_str().unwrap_or_default();
        let reached = dependencies(meta, &serde_json::json!({ "id": own }), dev);
        let top = self.ctx.evaluator.top();
        let path = |row: &Row| resolved(&if Path::new(&row.name).is_absolute() { PathBuf::from(&row.name) } else { top.join(&row.name) });
        let reads = |unit: &Compilation| -> Result<Vec<Row>, String> {
            store.build_reads(&key(&unit.message), &unit.hash)?.ok_or_else(|| format!("missing build reads of {}", unit.image.display()))
        };
        let unit = units.iter().find(|u| u.message == *message).ok_or("no Cargo compilation for this output")?;
        let mut read: BTreeSet<PathBuf> = reads(unit)?.iter().map(path).collect();
        let mut rows = Vec::new();
        let mut take = |package: &str, scripts: bool, read: &mut BTreeSet<PathBuf>| -> Result<(), String> {
            let script = |u: &Compilation| u.message["target"]["kind"].as_array().into_iter().flatten().any(|k| k == "custom-build");
            for other in units.iter().filter(|u| u.message["package_id"] == package && !u.message["executable"].is_string()) {
                if !scripts || script(other) {
                    let found = reads(other)?;
                    read.extend(found.iter().map(path));
                    rows.extend(found);
                }
            }
            Ok(())
        };
        take(own, true, &mut read)?;
        let own_library = harness_kind(&message["target"]) == Some("unit");
        let roots = library_roots(meta, &reached);
        let mut links = BTreeSet::new();
        loop {
            let found: Vec<String> = roots.iter()
                .filter(|(id, root)| !links.contains(*id) && !(own_library && *id == own) && read.contains(*root))
                .map(|(id, _)| id.clone()).collect();
            if found.is_empty() {
                break;
            }
            for id in found {
                take(&id, false, &mut read)?;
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
