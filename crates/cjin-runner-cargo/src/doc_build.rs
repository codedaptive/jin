use super::lock_stale::lock_stale;
use super::{compiled_inputs::compiled_inputs, doc_env::doc_env, package_of::package_of, rebuild::build_env, Cargo, CargoBuild};

use std::sync::Arc;

#[derive(Clone, Debug)]
pub(super) struct DocBuild {
    pub names: Vec<String>,
    pub env: Vec<(String, String)>,
    pub package: String,
    pub unknown: bool,
    _target: Option<Arc<tempfile::TempDir>>,
}

impl Cargo<'_> {
    pub(super) fn doc_build(&self, root: &str, build: &CargoBuild, reason: &str, end: Option<std::time::Instant>) -> Result<super::DocBuild, String> {
        let _exclusive = self.access.write().unwrap_or_else(|e| e.into_inner());
        let mut builds = self.doc_builds.lock().unwrap_or_else(|e| e.into_inner());
        let (first, made) = builds.entry(root.to_owned()).or_insert_with(|| (reason.to_owned(), self.make_doc_build(root, build, reason, end)));
        match made {
            Err(error) if first.as_str() != reason => {
                Err(error.replacen(&format!("tool fault: {first};"), &format!("tool fault: {reason};"), 1))
            }
            made => made.clone(),
        }
    }

    fn make_doc_build(&self, root: &str, build: &CargoBuild, reason: &str, end: Option<std::time::Instant>) -> Result<super::DocBuild, String> {
        let mut meta = self.workspace_meta(root, end)?;
        let workspace = &build.workspace;
        let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
        let (name, package) = package_of(&meta, &manifest)
            .ok_or_else(|| format!("{root}: no package of the workspace has its manifest there"))?;
        let packages = [name.to_owned()];
        let package = package.to_owned();
        let mut args = ["test", "--doc", "--message-format=json", "--manifest-path", &manifest.to_string_lossy(), "-p", &package]
            .map(String::from).to_vec();
        if self.locked(workspace) {
            args.push("--locked".into());
        }
        args.extend(["--", "--list", "--format", "terse"].map(String::from));
        let mut keep = self.build_keep();
        let mut env = build_env(end);
        env.push(("CARGO_TARGET_DIR".into(), build.target_dir.display().to_string()));
        let mut env = doc_env(env, &keep, |key| std::env::var(key).ok());
        keep.extend(self.ctx.config.caller_env.iter().cloned());
        let mut result = self.build_once(workspace, &meta, &args, &packages, &keep, &env, reason, end).map_err(lock_stale)?;
        let mut scratch = None;
        if !result.1.is_empty() {
            let dir = tempfile::Builder::new().prefix("cargo-doc-").tempdir_in(self.ctx.state)
                .map_err(|e| format!("4:{}: {e}", self.ctx.state.display()))?;
            let path = dir.path().display().to_string();
            Arc::make_mut(&mut meta)["target_directory"] = path.clone().into();
            env.retain(|(name, _)| name != "CARGO_TARGET_DIR");
            env.push(("CARGO_TARGET_DIR".into(), path.clone()));
            env.push(("CARGO_BUILD_BUILD_DIR".into(), path));
            result = self.build_once(workspace, &meta, &args, &packages, &keep, &env, reason, end).map_err(lock_stale)?;
            scratch = Some(Arc::new(dir));
        }
        let (out, missing, unobserved, _) = result;
        let names = out.lines().filter_map(|line| line.strip_suffix(": test")).map(String::from).collect();
        let target = scratch.as_ref().map_or(build.target_dir.as_path(), |dir| dir.path());
        let compiled = compiled_inputs(&out, workspace, target, &meta, self.ctx.evaluator, self.ctx.tracked)?;
        self.compiled.lock().unwrap_or_else(|e| e.into_inner()).extend(compiled);
        self.outputs.lock().unwrap_or_else(|e| e.into_inner())
            .collect(self, workspace, &meta, &out, &[], &unobserved)?;
        Ok(DocBuild { names, env, package, unknown: !missing.is_empty(), _target: scratch })
    }
}

#[cfg(test)]
#[path = "doc_build_tests.rs"]
mod tests;
