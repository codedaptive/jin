//! Cargo reports the build-script output directories separately from compiled files.
use super::{compilation::Compilation, snapshot::resolved};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(super) struct BuildFiles {
    target: PathBuf,
    incremental: PathBuf,
    search: BTreeSet<PathBuf>,
    directories: BTreeSet<PathBuf>,
    outputs: BTreeMap<PathBuf, Option<usize>>,
    generated: Vec<(Value, PathBuf)>,
}

impl BuildFiles {
    /// Registry outputs are pinned by the lock file. Local outputs need the producing unit's reads.
    pub(super) fn new(meta: &Value, output: &str, units: &[Compilation]) -> Result<Self, String> {
        let target = resolved(Path::new(meta["target_directory"].as_str().ok_or("no cargo target directory")?));
        let incremental = target.join("debug/incremental");
        let mut search = BTreeSet::new();
        let mut outputs = BTreeMap::new();
        let mut generated = Vec::new();
        for m in output.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
            if m["reason"] == "build-script-executed" {
                for path in m["linked_paths"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    let dir = path.strip_prefix("native=").unwrap_or(path);
                    search.insert(resolved(Path::new(dir)));
                }
                if let Some(dir) = m["out_dir"].as_str() {
                    generated.push((m["package_id"].clone(), resolved(Path::new(dir))));
                }
            } else if m["reason"] == "compiler-artifact" {
                let owner = units.iter().position(|u| u.message == m);
                let names = m["filenames"].as_array().into_iter().flatten().filter_map(Value::as_str);
                for name in names.chain(m["executable"].as_str()) {
                    let file = resolved(Path::new(name));
                    if outputs.insert(file.clone(), owner).is_some_and(|prev| prev != owner) {
                        return Err(format!("ambiguous Cargo output {}", file.display()));
                    }
                }
            }
        }
        // Cargo's per-unit layout gives rustc one search directory per dependency.
        search.extend(outputs.keys().filter_map(|file| file.parent()).filter(|d| d.ends_with("out")).map(Path::to_owned));
        let directories = outputs.keys().chain(generated.iter().map(|(_, dir)| dir))
            .flat_map(|path| path.ancestors().skip(1)).map(Path::to_owned).collect();
        Ok(Self { target, incremental, outputs, generated, directories, search })
    }

    pub(super) fn incremental_root(&self) -> &Path {
        &self.incremental
    }

    /// Keep ordinary inputs. Replace each target read with an edge to its producer; a target file only looked at
    /// (`stat`: rustc resolves the path of every `--extern` crate Cargo gives it, though it loads only those the unit
    /// uses) is no use of its producer and makes no edge (the k13 review: a unit is built from what it links). A file
    /// `declared` (under `outside`) is always kept: a declaration wins over every exclusion, the target folder and
    /// pinned sources included.
    pub(super) fn classify(&self, index: usize, unit: &Compilation, kinds: &mut BTreeMap<PathBuf, &'static str>,
        dependencies: &mut BTreeSet<usize>, incr: &mut super::incremental::IncrTrace,
        declared: &dyn Fn(&Path) -> bool) -> Result<(), String> {
        let mut own = BTreeSet::new();
        let mut stems = BTreeSet::new();
        let deps = self.target.join("debug/deps");
        for p in kinds.keys().filter(|p| p.extension().is_some_and(|e| e == "d")) {
            let file = resolved(p);
            if unit.owns(&file) {
                if file.parent() == Some(&deps) {
                    stems.insert(file.with_extension(""));
                }
                if let Some(dir) = file.parent().filter(|d| d.ends_with("out") && d.starts_with(self.target.join("debug/build"))) {
                    own.insert(dir.to_owned());
                }
            }
        }
        let mut unknown = BTreeSet::new();
        let mut dir_cache = std::collections::HashMap::new();
        kinds.retain(|path, kind| {
            let file = super::snapshot::resolved_cached(&mut dir_cache, path);
            if declared(path) || declared(&file) {
                return true;
            }
            if !file.starts_with(&self.target) {
                return !super::rows_from_dep_info::pinned_elsewhere(path);
            }
            if file.starts_with(&self.incremental) && incr.classify(&self.incremental, &file, kind) {
                return false;
            }
            if *kind == cjin_rows::LIST && (self.search.contains(&file) || file == deps) {
                return false;
            }
            if *kind == cjin_rows::STAT && (self.directories.contains(&file) || own.iter().any(|p| p.starts_with(&file))) {
                return false;
            }
            if let Some(owner) = self.outputs.get(&file) {
                if let Some(other) = owner.filter(|i| *i != index && *kind != cjin_rows::STAT) {
                    dependencies.insert(other);
                }
            } else if !unit.owns(&file) && !own.iter().any(|dir| file.starts_with(dir))
                && !self.generated.iter().any(|(id, dir)| *id == unit.message["package_id"] && file.starts_with(dir))
                && !(file.parent() == Some(&deps) && stems.iter().any(|stem| {
                    let name = file.to_string_lossy();
                    name.strip_prefix(stem.to_string_lossy().as_ref()).is_some_and(|ext| ext.starts_with('.') && ext.ends_with(".o"))
                }))
            {
                unknown.insert(format!("{kind} {}", file.display()));
            }
            false
        });
        if !unknown.is_empty() {
            return Err(format!("{} reads target files Cargo did not attribute: {unknown:?}", unit.image.display()));
        }
        Ok(())
    }
}

/// Gather the transitive inputs before publishing any unit, independent of message order.
pub(super) fn combined(index: usize, edges: &[BTreeSet<usize>], rows: &[Vec<cjin_rows::Row>]) -> Vec<cjin_rows::Row> {
    let mut reached = BTreeSet::new();
    let mut pending = vec![index];
    let mut result = BTreeSet::new();
    while let Some(i) = pending.pop() {
        if reached.insert(i) {
            result.extend(rows[i].iter().cloned());
            pending.extend(&edges[i]);
        }
    }
    result.into_iter().collect()
}
