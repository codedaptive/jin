use super::producer_error::ProducerError;
use crate::cargo_path;
use plain_path::canonical;
use super::{artifacts::Artifacts, build_level_rows, cargo_graph::{cargo_graph, Compilation}, dep_rows, Cargo, DepRows};
use cjin_rows::{Row, WT};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(super) struct Producer {
    pub(super) unit: String,
    pub(super) closure: Vec<String>,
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
    pub(super) fn new(root: &str, workspace: &Path, message: &Value, path: &Path, top: &Path, target_dir: &Path) -> Result<Self, String> {
        let target = &message["target"];
        let test = message["profile"]["test"] == true;
        let mut info = vec![path.with_extension("d")];
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
            info.push(path.with_file_name(format!("{stem}.d")));
        }
        let unit = super::key::key(message, top, target_dir)?;
        Ok(Self {
            closure: vec![unit.clone()],
            unit,
            primary: None,
            program: super::compilation::product(message).map(|(kind, name)| format!("{root}/{kind}/{name}")),
            linked: Vec::new(),
            links: None,
            root: root.into(), workspace: workspace.into(), info,
            source: target["src_path"].as_str().map(PathBuf::from),
            dev: test || target["kind"][0] == "example",
        })
    }

    pub(super) fn stored(&self, runner: &Cargo, hash: &str) -> Result<Option<Vec<Row>>, String> {
        let Some(store) = runner.reads else { return Ok(None) };
        let Some(rows) = runner.store.build_reads(store, &self.unit, self.primary.as_deref().unwrap_or(hash))
            .filter(|r| !r.is_empty()) else { return Ok(None) };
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
        let target = Path::new(meta["target_directory"].as_str().ok_or_else(|| "missing target directory".to_owned())?);
        let evaluator = runner.ctx.evaluator;
        let read = match dep_rows(&self.info, &self.workspace, target, evaluator, runner.ctx.tracked) {
            DepRows::Read(read) => read,
            DepRows::Unknown(gap) => return Err(ProducerError::DepInfoGone(gap.reason().to_owned())),
        };
        let (mut rows, _) = cargo_graph(runner, &meta, &self.root, Compilation::Product { dev: self.dev }, self.links.as_ref())?;
        rows.extend(self.linked.iter().cloned());
        rows.extend(build_level_rows(&runner.ctx, &self.root));
        if let Some(source) = &self.source {
            let source = cargo_path(source, plain_path::key)?;
            if let Ok(path) = source.strip_prefix(cargo_path(evaluator.top(), canonical)?) {
                rows.push(evaluator.now(WT, &path.to_string_lossy().replace('\\', "/")));
            }
        }
        rows.extend(read);
        Ok(rows)
    }
}

impl Artifacts {
    pub(super) fn collect(&mut self, runner: &Cargo, workspace: &Path, meta: &Value, out: &str, wanted: &[String]) -> Result<(), String> {
        let target = meta["target_directory"].as_str().ok_or("cargo metadata omitted target_directory")?;
        let top = cargo_path(runner.ctx.evaluator.top(), canonical)?;
        self.candidates(runner, meta, Path::new(target), &top)?;
        self.forget_rebuilt(workspace, wanted);
        self.targets.insert(cargo_path(Path::new(target), canonical)?);
        let units = runner.reads.map(|_| super::compilation::Compilation::from_output(meta, out)).transpose()?.unwrap_or_default();
        for message in out.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
            if message["reason"] != "compiler-artifact" {
                continue;
            }
            if runner.reads.is_some() && message["executable"].is_string() && !units.iter().any(|u| u.message == message) {
                continue;
            }
            let Some(root) = super::manifest_root::manifest_root(&message, &top)? else { continue };
            let files = message["filenames"].as_array().into_iter().flatten().filter_map(Value::as_str);
            for path in files.chain(message["executable"].as_str()).map(Path::new).collect::<std::collections::BTreeSet<_>>() {
                let mut producer = Producer::new(&root, workspace, &message, path, runner.ctx.evaluator.top(), Path::new(target))?;
                if path.extension().is_some_and(|ext| ext == "rmeta") {
                    producer.primary = units.iter().find(|u| u.message == message).map(|u| u.hash.clone());
                }
                if message["executable"].is_string() {
                    (producer.linked, producer.links) = runner.linked(meta, &message, &units, producer.dev)?;
                    producer.closure = super::closure_keys::closure_keys(&message, &units, producer.links.as_ref(),
                        runner.ctx.evaluator.top(), Path::new(target))?;
                }
                self.add(path, producer)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "products_tests.rs"]
mod tests;
