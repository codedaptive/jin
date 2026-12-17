//! Match Cargo outputs to the package and compilation that produced them.
use super::{artifacts::Artifacts, build_level_rows, cargo_graph::{cargo_graph, Compilation}, rows_from_dep_info, Cargo};
use cjin_rows::{Row, WT};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(super) struct Producer {
    unit: String,
    primary: Option<String>,
    pub(super) program: Option<String>,
    pub(super) linked: Vec<Row>,
    /// The packages whose library it links, by cargo's id (`Cargo::linked`); None when nothing tells.
    pub(super) links: Option<std::collections::BTreeSet<String>>,
    root: String,
    workspace: PathBuf,
    source: Option<PathBuf>,
    info: PathBuf,
    dev: bool,
}

impl Producer {
    /// A normal binary does not link its package's dev-dependencies. Examples and harnesses can.
    fn new(root: &str, workspace: &Path, message: &Value, path: &Path) -> Self {
        let target = &message["target"];
        let test = message["profile"]["test"] == true;
        let info = path.with_extension("d");
        let info = match path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("lib")) {
            Some(stem) if !info.is_file() => path.with_file_name(format!("{stem}.d")),
            _ => info,
        };
        Self {
            unit: super::compilation::key(message),
            primary: None,
            program: super::compilation::product(message).map(|(kind, name)| format!("{root}/{kind}/{name}")),
            linked: Vec::new(),
            links: None,
            root: root.into(), workspace: workspace.into(), info,
            source: target["src_path"].as_str().map(PathBuf::from),
            dev: test || target["kind"][0] == "example",
        }
    }

    /// A Cargo freshness decision cannot certify an undeclared build input. A stored read is judged as every stored
    /// row is (`RowSource::current`): a settled row never makes it stale.
    pub(super) fn stored(&self, runner: &Cargo, hash: &str) -> Result<Option<Vec<Row>>, String> {
        let Some(store) = runner.reads else { return Ok(None) };
        let rows = store.build_reads(&self.unit, self.primary.as_deref().unwrap_or(hash))?.filter(|r| !r.is_empty())
            .ok_or("no stored build reads for these artifact bytes")?;
        for row in rows.iter().chain(&self.linked) {
            if runner.ctx.evaluator.current(row) != row.hash {
                return Err(format!("stored build reads changed at {}", row.name));
            }
        }
        Ok(Some(rows))
    }

    /// Include the target's own dep-info even for binary-only packages and examples outside src.
    pub(super) fn rows(&self, runner: &Cargo, hash: &str) -> Result<Vec<Row>, String> {
        let reads = self.stored(runner, hash)?;
        if reads.is_none() && self.program.is_some() {
            return Err("missing build store".into());
        }
        let mut rows = self.compiled(runner)?;
        rows.extend(reads.unwrap_or_default());
        Ok(rows)
    }

    /// What this output was built from as the compiler and Cargo said when it was built, without its traced build
    /// reads: the local packages it links, the products linked into it, its manifests, its root source and the files
    /// its dep-info names.
    pub(super) fn compiled(&self, runner: &Cargo) -> Result<Vec<Row>, String> {
        let (mut rows, _) = cargo_graph(runner, &self.root, Compilation::Product { dev: self.dev }, self.links.as_ref())?;
        rows.extend(self.linked.iter().cloned());
        rows.extend(build_level_rows(&runner.ctx, &self.root));
        let evaluator = runner.ctx.evaluator;
        if let Some(path) = self.source.as_ref().and_then(|p| p.strip_prefix(evaluator.top()).ok()) {
            rows.push(evaluator.now(WT, &path.to_string_lossy().replace('\\', "/")));
        }
        if self.info.is_file() {
            let meta = runner.workspace_meta(&self.root)?;
            let target = Path::new(meta["target_directory"].as_str().ok_or("missing target directory")?);
            rows.extend(rows_from_dep_info(&self.info, &self.workspace, target, evaluator)?);
        }
        Ok(rows)
    }
}

impl Artifacts {
    /// Metadata defines the boundary. Only this invocation's compiler messages identify files.
    pub(super) fn collect(&mut self, runner: &Cargo, workspace: &Path, meta: &Value, out: &str,
        units: &[super::compilation::Compilation]) -> Result<(), String> {
        let target = meta["target_directory"].as_str().ok_or("cargo metadata omitted target_directory")?;
        self.candidates(runner, meta, Path::new(target));
        self.files.retain(|_, (_, p)| p.workspace != workspace);
        self.staged.retain(|path, _| self.files.contains_key(&super::snapshot::resolved(path)));
        self.targets.insert(Path::new(target).canonicalize().map_err(|e| format!("{target}: {e}"))?);
        for message in out.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
            if message["reason"] != "compiler-artifact" {
                continue;
            }
            let Some(manifest) = message["manifest_path"].as_str().map(Path::new) else { continue };
            let Some(root) = manifest.parent().and_then(|p| p.strip_prefix(runner.ctx.evaluator.top()).ok()) else { continue };
            let root = root.to_string_lossy().replace('\\', "/");
            let unit = units.iter().find(|u| u.message == message);
            let files = message["filenames"].as_array().into_iter().flatten().filter_map(Value::as_str);
            for path in files.chain(message["executable"].as_str()).map(Path::new).collect::<std::collections::BTreeSet<_>>() {
                let mut producer = Producer::new(&root, workspace, &message, path);
                if path.extension().is_some_and(|ext| ext == "rmeta") {
                    producer.primary = unit.map(|u| u.hash.clone());
                }
                if message["executable"].is_string() {
                    (producer.linked, producer.links) = runner.linked(meta, &message, units, producer.dev)?;
                }
                let reused = unit.filter(|u| super::snapshot::resolved(path) == u.image).map(|u| u.stamp.clone());
                self.add(path, reused, producer);
            }
        }
        Ok(())
    }
}
