use crate::{compilation::Compilation, Cargo};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::SystemTime;

impl Cargo<'_> {
    pub(crate) fn compile_args(&self, workspace: &Path, meta: &Value, mut args: Vec<String>, reason: &str)
        -> Result<(String, BTreeSet<String>, crate::units_untracked::UnitsUntracked), String> {
        let locked = self.locked(workspace);
        if locked {
            args.push("--locked".into());
        }
        let classify = |e: String| crate::lock_stale::lock_stale(locked, &e).unwrap_or(e);
        if self.reads.is_none() {
            let args: Vec<_> = args.iter().map(String::as_str).collect();
            let env = self.workspace_env(workspace, reason)?;
            let output = crate::run_cargo::run_cargo(&args, self.ctx.evaluator.top(), &env, reason).map_err(classify)?;
            return Ok((crate::library::archives(&output, None)?, BTreeSet::new(), Default::default()));
        }
        let mut cleaned = BTreeSet::new();
        loop {
            let started = SystemTime::now();
            let (mut trace, unseen) = self.trace_build(workspace, &args, reason).map_err(classify)?;
            trace.output = crate::library::archives(&trace.output, Some(&trace))?;
            self.ctx.evaluator.forget();
            let units = Compilation::from_output(meta, &trace.output)?;
            let (missing, unobserved, untracked) = self.verify(&units, &trace, unseen, started, meta)?;
            if missing.is_empty() {
                return Ok((trace.output, unobserved, untracked));
            }
            let missing: Vec<_> = missing.into_iter().collect();
            for package in &missing {
                if !cleaned.insert(package.clone()) {
                    return Err(format!("no matching traced build reads after rebuilding {package}"));
                }
            }
            self.clean_packages(workspace, &workspace.join("Cargo.toml").to_string_lossy(), &missing, reason)?;
        }
    }
}
