use super::producer_error::ProducerError;
use super::{artifacts::Artifacts, build_level_rows, cargo_graph::{cargo_graph, Compilation}, rows_from_dep_info, Cargo};
use cjin_rows::{Row, WT};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(super) struct Producer {
    pub(super) unit: String,
    unobserved: bool,
    primary: Option<String>,
    image: Option<PathBuf>,
    pub(super) also: Vec<Producer>,
    pub(super) program: Option<String>,
    pub(super) linked: Vec<Row>,
    pub(super) links: Option<std::collections::BTreeSet<String>>,
    pub(super) root: String,
    pub(super) workspace: PathBuf,
    source: Option<PathBuf>,
    pub(super) info: Vec<PathBuf>,
    dev: bool,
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
        if let Some(binary) = script(target, path) { info.insert(0, binary.with_extension("d")); }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
            info.push(path.with_file_name(format!("{stem}.d")));
        }
        Self {
            unit: super::key::key(message, top, target_dir),
            unobserved: false, primary: None, image: None, also: Vec::new(),
            program: super::compilation::product(message).map(|(kind, name)| format!("{root}/{kind}/{name}")),
            linked: Vec::new(), links: None,
            root: root.into(), workspace: workspace.into(), info,
            source: target["src_path"].as_str().map(PathBuf::from),
            dev: message["profile"]["test"] == true || target["kind"][0] == "example",
        }
    }

    pub(super) fn stored(&self, runner: &Cargo, hash: &str) -> Result<Option<Vec<Row>>, String> {
        let Some(_) = runner.reads else { return Ok(None) };
        let rows = if self.unobserved {
            Vec::new()
        } else {
            let Some(image) = &self.image else { return Ok(None) };
            let Some((rows, _)) = runner.store.recorded(image, &self.unit, self.primary.as_deref().unwrap_or(hash))
                .filter(|(r, _)| !r.is_empty()) else { return Ok(None) };
            rows.to_vec()
        };
        for row in rows.iter().chain(&self.linked) {
            if runner.ctx.evaluator.current(row) != row.hash { return Err(format!("stored build reads changed at {}", row.name)); }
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
        for also in &self.also {
            rows.extend(also.rows(runner, also.primary.as_deref().unwrap_or(hash))?);
        }
        Ok(rows)
    }

    pub(super) fn compiled(&self, runner: &Cargo) -> Result<Vec<Row>, ProducerError> {
        let meta = runner.metadata_of(&self.workspace, None)?;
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
        if let Some(own) = self.own_targets.get(workspace).cloned() { self.candidates(runner, meta, &own); }
        self.forget_rebuilt(workspace, wanted);
        self.targets.insert(Path::new(target).canonicalize().map_err(|e| format!("{target}: {e}"))?);
        let units = runner.reads.map(|_| super::compilation::Compilation::from_output(meta, out)).transpose()?.unwrap_or_default();
        let mut scripts = BTreeMap::<String, BTreeMap<String, Producer>>::new();
        let mut runs = BTreeMap::<String, Vec<PathBuf>>::new();
        for message in out.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
            let package = message["package_id"].as_str();
            if let (Some("build-script-executed"), Some(id)) = (message["reason"].as_str(), package) {
                runs.entry(id.into()).or_default().extend(message["out_dir"].as_str().map(PathBuf::from));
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
                producer.image = unit.map(|u| u.image.clone());
                producer.unobserved = unobserved.contains(&producer.unit);
                if path.extension().is_some_and(|ext| ext == "rmeta") { producer.primary = unit.map(|u| u.hash.clone()); }
                if message["executable"].is_string() {
                    (producer.linked, producer.links) = runner.linked(meta, &message, &units, producer.dev, unobserved)?;
                }
                if let (Some(id), Some(binary)) = (package, script(&message["target"], path)) {
                    self.add(path, producer.clone());
                    self.add(&binary, producer.clone());
                    producer.primary = unit.map(|u| u.hash.clone());
                    scripts.entry(id.into()).or_default().entry(producer.unit.clone()).or_insert(producer);
                } else { self.add(path, producer); }
            }
        }
        self.build_script_runs(scripts, runs);
        Ok(())
    }
}

#[cfg(test)]
#[path = "products_tests.rs"]
mod tests;
