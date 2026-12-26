use crate::{compilation::Compilation, Cargo};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::SystemTime;

impl Cargo<'_> {
    pub(crate) fn compile_args(&self, workspace: &Path, manifest: &str, meta: &Value, mut args: Vec<String>, reason: &str)
        -> Result<(String, BTreeSet<String>, crate::units_untracked::UnitsUntracked), cjin_runner::RunFault> {
        let locked = self.locked(workspace);
        if locked {
            args.push("--locked".into());
        }
        let top = self.ctx.evaluator.top();
        if self.reads.is_none() {
            let args: Vec<_> = args.iter().map(String::as_str).collect();
            let env = self.workspace_env(workspace)?;
            let output = crate::run_cargo::run_cargo(&args, top, &env, reason, &self.bound_faults, &crate::fault_key::fault_key(workspace))
                .map_err(|e| crate::workspace_run_fault::workspace_run_fault(top, locked, e))?;
            return Ok((crate::library::archives(&output, None)?, BTreeSet::new(), Default::default()));
        }
        let mut cleaned = BTreeSet::new();
        loop {
            let started = SystemTime::now();
            let (mut trace, unseen) = self.trace_build(workspace, &args, reason,
                |error| crate::workspace_fault::workspace_fault(top, locked, error))?;
            let ended = SystemTime::now();
            let written = cjin_execution::record_written(
                trace.processes.values().flat_map(|process| &process.writes).map(|path| cjin_runner::resolved(path)),
            );
            self.made.lock().unwrap_or_else(|e| e.into_inner())
                .extend(written.into_iter().map(|(path, record)| (path, (ended, record))));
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
                    return Err(format!("no matching traced build reads after rebuilding {package}").into());
                }
            }
            self.clean_packages(workspace, manifest, &missing, reason)?;
        }
    }
}
