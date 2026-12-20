use super::producer_error::ProducerError;
use super::{artifacts::Artifacts, build_level_rows, cargo_graph::{cargo_graph, Compilation}, rows_from_dep_info, Cargo};
use cjin_rows::{Row, WT};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(super) struct Producer {
    unit: String, unobserved: bool, primary: Option<String>,
    pub(super) program: Option<String>, pub(super) linked: Vec<Row>,
    pub(super) links: Option<std::collections::BTreeSet<String>>,
    pub(super) root: String, pub(super) workspace: PathBuf,
    source: Option<PathBuf>, pub(super) info: Vec<PathBuf>, dev: bool,
}

fn script(target: &Value, path: &Path) -> Option<PathBuf> {
    if target["kind"][0] != "custom-build" { return None; }
    let (_, hash) = path.parent()?.file_name()?.to_str()?.rsplit_once('-')?;
    Some(path.with_file_name(format!("{}-{hash}", target["name"].as_str()?.replace('-', "_"))))
}

impl Producer {
    pub(super) fn new(root: &str, workspace: &Path, message: &Value, path: &Path, top: &Path, target_dir: &Path) -> Self {
        let target = &message["target"];
        let mut info = vec![path.with_extension("d")];
        if let Some(binary) = script(target, path) { info.push(binary.with_extension("d")); }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
            info.push(path.with_file_name(format!("{stem}.d")));
        }
        Self {
            unit: super::key::key(message, top, target_dir), unobserved: false, primary: None,
            program: super::compilation::product(message).map(|(kind, name)| format!("{root}/{kind}/{name}")),
            linked: Vec::new(), links: None, root: root.into(), workspace: workspace.into(), info,
            source: target["src_path"].as_str().map(PathBuf::from),
            dev: message["profile"]["test"] == true || target["kind"][0] == "example",
        }
    }

    pub(super) fn stored(&self, runner: &Cargo, hash: &str) -> Result<Option<Vec<Row>>, String> {
        let Some(store) = runner.reads else { return Ok(None) };
        let rows = if self.unobserved {
            Vec::new()
        } else {
            let Some(rows) = runner.store.build_reads(store, &self.unit, self.primary.as_deref().unwrap_or(hash))
                .filter(|r| !r.is_empty()) else { return Ok(None) };
            rows
        };
        for row in rows.iter().chain(&self.linked) {
            if runner.ctx.evaluator.current(row) != row.hash {
                return Err(format!("stored build reads changed at {}", row.name));
            }
        }
        Ok(Some(rows))
    }

    pub(super) fn rows(&self, runner: &Cargo, hash: &str) -> Result<Vec<Row>, ProducerError> {
        let reads = self.stored(runner, hash)?;
        if reads.is_none() && runner.reads.is_some() {
            return Err(ProducerError::Other("no stored build reads for these artifact bytes".into()));
        }
        if reads.is_none() && self.program.is_some() {
            return Err(ProducerError::Other("missing build store".into()));
        }
        let mut rows = self.compiled(runner)?;
        rows.extend(reads.unwrap_or_default());
        Ok(rows)
    }

    pub(super) fn compiled(&self, runner: &Cargo) -> Result<Vec<Row>, ProducerError> {
        let (mut rows, _) = cargo_graph(runner, &self.root, Compilation::Product { dev: self.dev }, self.links.as_ref())?;
        rows.extend(self.linked.iter().cloned());
        rows.extend(build_level_rows(&runner.ctx, &self.root));
        let evaluator = runner.ctx.evaluator;
        if let Some(path) = self.source.as_ref().and_then(|p| p.strip_prefix(evaluator.top()).ok()) {
            rows.push(evaluator.now(WT, &path.to_string_lossy().replace('\\', "/")));
        }
        let meta = runner.workspace_meta(&self.root)?;
        let target = Path::new(meta["target_directory"].as_str().ok_or_else(|| "missing target directory".to_owned())?);
        for info in &self.info {
            if let Some(read) = rows_from_dep_info(info, &self.workspace, target, evaluator, runner.ctx.tracked)? {
                rows.extend(read);
                return Ok(rows);
            }
        }
        Err(ProducerError::DepInfoGone(format!(
            "{}: the dep-info Cargo wrote for it is gone, so what it was built from is unknown", self.info[0].display()
        )))
    }
}

impl Artifacts {
    fn generated(&mut self, dir: &Path, producer: &Producer) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() { self.generated(&entry.path(), producer); }
            if kind.is_file() { self.add(&entry.path(), producer.clone()); }
        }
    }

    pub(super) fn collect(&mut self, runner: &Cargo, workspace: &Path, meta: &Value, out: &str, wanted: &[String],
        unobserved: &std::collections::BTreeSet<String>) -> Result<(), String> {
        let target = meta["target_directory"].as_str().ok_or("cargo metadata omitted target_directory")?;
        self.candidates(runner, meta, Path::new(target));
        self.forget_rebuilt(workspace, wanted);
        self.targets.insert(Path::new(target).canonicalize().map_err(|e| format!("{target}: {e}"))?);
        let units = runner.reads.map(|_| super::compilation::Compilation::from_output(meta, out)).transpose()?.unwrap_or_default();
        let mut scripts = std::collections::BTreeMap::<String, Option<(Producer, Vec<PathBuf>)>>::new();
        for message in out.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
            let package = message["package_id"].as_str();
            if let (Some("build-script-executed"), Some(id)) = (message["reason"].as_str(), package) {
                let Some(Some((_, runs))) = scripts.get_mut(id) else { continue };
                runs.extend(message["out_dir"].as_str().map(PathBuf::from));
            }
            if message["reason"] != "compiler-artifact" { continue; }
            let unit = units.iter().find(|u| u.message == message);
            if runner.reads.is_some() && message["executable"].is_string() && unit.is_none() { continue; }
            let Some(manifest) = message["manifest_path"].as_str().map(Path::new) else { continue };
            let Some(root) = manifest.parent().and_then(|p| p.strip_prefix(runner.ctx.evaluator.top()).ok()) else { continue };
            let root = root.to_string_lossy().replace('\\', "/");
            let files = message["filenames"].as_array().into_iter().flatten().filter_map(Value::as_str);
            for path in files.chain(message["executable"].as_str()).map(Path::new).collect::<std::collections::BTreeSet<_>>() {
                let mut producer = Producer::new(&root, workspace, &message, path, runner.ctx.evaluator.top(), Path::new(target));
                producer.unobserved = unobserved.contains(&producer.unit);
                if path.extension().is_some_and(|ext| ext == "rmeta") { producer.primary = unit.map(|u| u.hash.clone()); }
                if message["executable"].is_string() {
                    (producer.linked, producer.links) = runner.linked(meta, &message, &units, producer.dev, unobserved)?;
                }
                if let (Some(id), Some(binary)) = (package, script(&message["target"], path)) {
                    self.add(path, producer.clone());
                    self.add(&binary, producer.clone());
                    producer.primary = unit.map(|u| u.hash.clone());
                    scripts.entry(id.into()).and_modify(|p| *p = None).or_insert(Some((producer, Vec::new())));
                } else { self.add(path, producer); }
            }
        }
        for (producer, runs) in scripts.into_values().flatten() {
            for dir in runs {
                let Some(run) = dir.parent() else { continue };
                self.generated(&dir, &producer);
                for file in ["output", "root-output", "invoked.timestamp", "stderr"] { self.add(&run.join(file), producer.clone()); }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "products_tests.rs"]
mod tests;
