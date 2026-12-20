use super::{compiled_inputs::compiled_inputs, doc_env::doc_env, package_of::package_of, rebuild::build_env, Cargo, CargoBuild};

impl Cargo<'_> {
    pub(super) fn doc_build(&self, root: &str, build: &CargoBuild, reason: &str) -> Result<super::DocBuild, String> {
        let _exclusive = self.access.write().unwrap_or_else(|e| e.into_inner());
        let mut builds = self.doc_builds.lock().unwrap_or_else(|e| e.into_inner());
        let (first, made) = builds.entry(root.to_owned()).or_insert_with(|| (reason.to_owned(), self.make_doc_build(root, build, reason)));
        match made {
            Err(error) if first.as_str() != reason => {
                Err(error.replacen(&format!("tool fault: {first};"), &format!("tool fault: {reason};"), 1))
            }
            made => made.clone(),
        }
    }

    fn make_doc_build(&self, root: &str, build: &CargoBuild, reason: &str) -> Result<super::DocBuild, String> {
        let meta = self.workspace_meta(root)?;
        let workspace = &build.workspace;
        let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
        let (_, package) = package_of(&meta, &manifest)
            .ok_or_else(|| format!("{root}: no package of the workspace has its manifest there"))?;
        let package = package.to_owned();
        let args = ["test", "--doc", "--message-format=json", "--manifest-path", &manifest.to_string_lossy(), "-p", &package,
            "--", "--list", "--format", "terse"].map(String::from);
        let mut keep = self.build_keep();
        let mut env = build_env();
        env.push(("CARGO_TARGET_DIR".into(), build.target_dir.display().to_string()));
        let env = doc_env(env, &keep, |key| std::env::var(key).ok());
        keep.extend(self.ctx.config.caller_env.iter().cloned());
        let (out, missing, unobserved, _) = self.build_once(workspace, &meta, &args, &keep, &env, reason)?;
        let names = out.lines().filter_map(|line| line.strip_suffix(": test")).map(String::from).collect();
        if !missing.is_empty() {
            return Ok((names, Err(format!("missing traced doc build reads for {}", missing.into_iter().collect::<Vec<_>>().join(", ")))));
        }
        let compiled = compiled_inputs(&out, workspace, &build.target_dir, &meta, self.ctx.evaluator, self.ctx.tracked)?;
        self.compiled.lock().unwrap_or_else(|e| e.into_inner()).extend(compiled);
        self.outputs.lock().unwrap_or_else(|e| e.into_inner())
            .collect(self, workspace, &meta, &out, &[], &unobserved)?;
        Ok((names, Ok((env, package))))
    }
}

#[cfg(test)]
#[path = "doc_build_tests.rs"]
mod tests;
