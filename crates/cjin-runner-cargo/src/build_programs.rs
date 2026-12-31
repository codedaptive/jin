use super::{compiled_inputs::compiled_inputs, rebuild::build_env, Cargo};
use std::path::Path;
use std::time::Instant;

impl Cargo<'_> {
    pub(super) fn build_programs(&self, root: &str, workspace: &Path, owners: &[(String, String)], reason: &str, end: Option<Instant>)
        -> Result<(), String> {
        let meta = self.hold_target(root, self.workspace_meta(root, end)?)?;
        let target = Path::new(meta["target_directory"].as_str().ok_or("missing target directory")?);
        let kept = if self.reads.is_some() { self.fill_target(workspace, &meta, reason, end)? } else { Vec::new() };
        let mut args = ["build", "--profile", "test", "--keep-going", "--message-format=json", "--manifest-path",
            &workspace.join("Cargo.toml").to_string_lossy()].map(String::from).to_vec();
        let mut wanted = Vec::new();
        let mut packages = Vec::new();
        for (owner, id) in owners {
            wanted.push(owner.clone());
            args.extend(["-p".into(), id.clone()]);
            packages.extend(meta["packages"].as_array().into_iter().flatten()
                .find(|package| package["id"].as_str() == Some(id.as_str()))
                .and_then(|package| package["name"].as_str()).map(String::from));
        }
        args.push("--bins".into());
        if self.locked(workspace) {
            args.push("--locked".into());
        }
        let mut env = if self.reads.is_some() { build_env(end) } else { Vec::new() };
        env.extend(self.target_env(workspace));
        let (out, unobserved, _) = self.compile_filled(workspace, &kept, reason, end, || {
            self.build_traced(workspace, &meta, &args, &packages, &self.build_keep(), &env, reason, end)
        })?;
        let compiled = compiled_inputs(&out, workspace, target, &meta, self.ctx.evaluator, self.ctx.tracked)?;
        self.compiled.lock().unwrap_or_else(|e| e.into_inner()).extend(compiled);
        self.outputs.lock().unwrap_or_else(|e| e.into_inner()).collect(self, workspace, &meta, &out, &wanted, &unobserved)
    }
}

#[cfg(test)]
#[path = "build_programs_tests.rs"]
mod tests;
