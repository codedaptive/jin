use super::producer_error::ProducerError;
use super::{artifacts::Artifacts, build_level_rows, cargo_graph::{cargo_graph, Compilation}, rows_from_dep_info, Cargo};
use cjin_rows::{Row, WT};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(super) struct Producer {
    pub(super) unit: String,
    pub(super) closure: Vec<String>,
    unobserved: bool,
    primary: Option<String>,
    pub(super) program: Option<String>,
    pub(super) linked: Vec<Row>,
    pub(super) links: Option<std::collections::BTreeSet<String>>,
    pub(super) root: String,
    pub(super) workspace: PathBuf,
    source: Option<PathBuf>,
    pub(super) info: Vec<PathBuf>,
    dev: bool,
}

impl Producer {
    pub(super) fn new(root: &str, workspace: &Path, message: &Value, path: &Path, top: &Path, target_dir: &Path) -> Self {
        let target = &message["target"];
        let test = message["profile"]["test"] == true;
        let mut info = vec![path.with_extension("d")];
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
            info.push(path.with_file_name(format!("{stem}.d")));
        }
        let unit = super::key::key(message, top, target_dir);
        Self {
            closure: vec![unit.clone()],
            unit,
            unobserved: false,
            primary: None,
            program: super::compilation::product(message).map(|(kind, name)| format!("{root}/{kind}/{name}")),
            linked: Vec::new(),
            links: None,
            root: root.into(), workspace: workspace.into(), info,
            source: target["src_path"].as_str().map(PathBuf::from),
            dev: test || target["kind"][0] == "example",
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
            if !super::stored_current::stored_current(runner.ctx.evaluator, runner.ctx.tracked, row) {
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
        let meta = runner.owner_meta(&self.root)?.ok_or_else(|| format!("{} is not a cargo package", self.root))?;
        let (mut rows, _) = cargo_graph(runner, &meta, &self.root, Compilation::Product { dev: self.dev }, self.links.as_ref())?;
        rows.extend(self.linked.iter().cloned());
        rows.extend(build_level_rows(&runner.ctx, &self.root));
        let evaluator = runner.ctx.evaluator;
        if let Some(path) = self.source.as_ref().and_then(|p| p.strip_prefix(evaluator.top()).ok()) {
            rows.push(evaluator.now(WT, &path.to_string_lossy().replace('\\', "/")));
        }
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
    pub(super) fn collect(&mut self, runner: &Cargo, workspace: &Path, meta: &Value, out: &str, wanted: &[String],
        unobserved: &std::collections::BTreeSet<String>) -> Result<(), String> {
        let target = meta["target_directory"].as_str().ok_or("cargo metadata omitted target_directory")?;
        self.candidates(runner, meta, Path::new(target));
        self.forget_rebuilt(workspace, wanted);
        self.targets.insert(Path::new(target).canonicalize().map_err(|e| format!("{target}: {e}"))?);
        let units = runner.reads.map(|_| super::compilation::Compilation::from_output(meta, out)).transpose()?.unwrap_or_default();
        for message in out.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
            if message["reason"] != "compiler-artifact" {
                continue;
            }
            if runner.reads.is_some() && message["executable"].is_string() && !units.iter().any(|u| u.message == message) {
                continue;
            }
            let Some(manifest) = message["manifest_path"].as_str().map(Path::new) else { continue };
            let Some(root) = manifest.parent().and_then(|p| p.strip_prefix(runner.ctx.evaluator.top()).ok()) else { continue };
            let root = root.to_string_lossy().replace('\\', "/");
            let files = message["filenames"].as_array().into_iter().flatten().filter_map(Value::as_str);
            for path in files.chain(message["executable"].as_str()).map(Path::new).collect::<std::collections::BTreeSet<_>>() {
                let mut producer = Producer::new(&root, workspace, &message, path, runner.ctx.evaluator.top(), Path::new(target));
                producer.unobserved = unobserved.contains(&producer.unit);
                if path.extension().is_some_and(|ext| ext == "rmeta") {
                    producer.primary = units.iter().find(|u| u.message == message).map(|u| u.hash.clone());
                }
                if message["executable"].is_string() {
                    (producer.linked, producer.links) = runner.linked(meta, &message, &units, producer.dev, unobserved)?;
                    producer.closure = super::closure_keys::closure_keys(&message, &units, producer.links.as_ref(),
                        runner.ctx.evaluator.top(), Path::new(target));
                }
                self.add(path, producer);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "products_tests.rs"]
mod tests;
