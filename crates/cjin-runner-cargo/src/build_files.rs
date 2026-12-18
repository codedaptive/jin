use super::{compilation::Compilation, snapshot::resolved};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(super) struct BuildFiles {
    target: PathBuf,
    search: BTreeSet<PathBuf>,
    directories: BTreeSet<PathBuf>,
    outputs: BTreeMap<PathBuf, Option<usize>>,
    generated: Vec<(Value, PathBuf, Producer)>,
}

enum Producer {
    Units(Vec<usize>),
    Pinned,
    Unknown,
}

fn producer(id: &Value, meta: &Value, units: &[Compilation]) -> Producer {
    let matches: Vec<_> = units.iter().enumerate().filter(|(_, u)| {
        u.message["target"]["kind"][0] == "custom-build" && u.message["package_id"] == *id
    }).map(|(i, _)| i).collect();
    if !matches.is_empty() {
        return Producer::Units(matches);
    }
    match meta["packages"].as_array().into_iter().flatten().find(|p| p["id"] == *id) {
        Some(p) if Compilation::pinned(p) => Producer::Pinned,
        _ => Producer::Unknown,
    }
}

impl BuildFiles {
    pub(super) fn new(meta: &Value, output: &str, units: &[Compilation]) -> Result<Self, String> {
        let target = resolved(Path::new(meta["target_directory"].as_str().ok_or("no cargo target directory")?));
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
                    let id = &m["package_id"];
                    generated.push((id.clone(), resolved(Path::new(dir)), producer(id, meta, units)));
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
        search.extend(outputs.keys().filter_map(|file| file.parent()).filter(|d| d.ends_with("out")).map(Path::to_owned));
        let directories = outputs.keys().chain(generated.iter().map(|(_, dir, _)| dir))
            .flat_map(|path| path.ancestors().skip(1)).map(Path::to_owned).collect();
        Ok(Self { target, outputs, generated, directories, search })
    }

    fn generated_by(&self, file: &Path, package: &Value, kind: &str) -> Result<&[usize], String> {
        let mut matches = self.generated.iter().filter(|(_, dir, _)| file.starts_with(dir));
        if matches.clone().any(|(id, _, _)| id == package || kind == cjin_rows::STAT) {
            return Ok(&[]);
        }
        match matches.next() {
            Some((_, _, Producer::Units(indices))) => Ok(indices),
            Some((_, _, Producer::Pinned)) => Ok(&[]),
            Some((_, _, Producer::Unknown)) | None => Err(format!("{kind} {}", file.display())),
        }
    }

    pub(super) fn classify(&self, index: usize, unit: &Compilation, kinds: &mut BTreeMap<PathBuf, &'static str>,
        dependencies: &mut BTreeSet<usize>, declared: &dyn Fn(&Path) -> bool, absent: &dyn Fn(&Path) -> bool) -> Result<(), String> {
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
        kinds.retain(|path, kind| {
            let file = resolved(path);
            if declared(path) || declared(&file) {
                return true;
            }
            if !file.starts_with(&self.target) {
                return !super::pinned_elsewhere::pinned_elsewhere(path);
            }
            if *kind == cjin_rows::LIST && (self.search.contains(&file) || file == deps) {
                return false;
            }
            if *kind == cjin_rows::STAT && (self.directories.contains(&file) || own.iter().any(|p| p.starts_with(&file))) {
                return false;
            }
            let owners = if let Some(owner) = self.outputs.get(&file) {
                Ok(owner.as_slice())
            } else if unit.owns(&file) || own.iter().any(|dir| file.starts_with(dir))
                || (file.parent() == Some(&deps) && stems.iter().any(|stem| {
                    let name = file.to_string_lossy();
                    name.strip_prefix(stem.to_string_lossy().as_ref()).is_some_and(|ext| ext.starts_with('.') && ext.ends_with(".o"))
                }))
            {
                return false;
            } else {
                self.generated_by(&file, &unit.message["package_id"], kind)
            };
            match owners {
                _ if *kind != cjin_rows::LIST && absent(&file) => {}
                Ok(indices) if *kind != cjin_rows::STAT => dependencies.extend(indices.iter().copied().filter(|&i| i != index)),
                Err(read) => { unknown.insert(read); }
                _ => {}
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

#[cfg(test)]
#[path = "build_files_tests.rs"]
mod tests;
