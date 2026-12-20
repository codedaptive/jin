use super::{compiled_inputs::compiled_inputs, doc_env::doc_env, rebuild::build_env, Cargo, CargoBuild};

impl Cargo<'_> {
    pub(super) fn doc_build(&self, root: &str, build: &CargoBuild, reason: &str) -> Result<super::DocBuild, String> {
        let mut builds = self.doc_builds.lock().unwrap_or_else(|e| e.into_inner());
        builds.entry(root.to_owned()).or_insert_with(|| {
            let meta = self.workspace_meta(root)?;
            let workspace = &build.workspace;
            let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
            let args = ["test", "--doc", "--message-format=json", "--manifest-path", &manifest.to_string_lossy(),
                "--", "--list", "--format", "terse"].map(String::from);
            let mut keep = self.build_keep();
            let mut env = build_env();
            env.push(("CARGO_TARGET_DIR".into(), build.target_dir.display().to_string()));
            let env = doc_env(env, &keep, |key| std::env::var(key).ok());
            keep.extend(self.ctx.config.caller_env.iter().cloned());
            let (out, unobserved, _) = self.build_traced(workspace, &meta, &args, &keep, &env, reason)?;
            let compiled = compiled_inputs(&out, workspace, &build.target_dir, &meta, self.ctx.evaluator, self.ctx.tracked)?;
            self.compiled.lock().unwrap_or_else(|e| e.into_inner()).extend(compiled);
            self.outputs.lock().unwrap_or_else(|e| e.into_inner())
                .collect(self, workspace, &meta, &out, &[], &unobserved)?;
            Ok((env, out.lines().filter_map(|line| line.strip_suffix(": test")).map(String::from).collect()))
        }).clone()
    }
}
