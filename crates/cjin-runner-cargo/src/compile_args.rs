use crate::{artifacts::Artifacts, compilation::Compilation, listing_build::ListingBuild, Cargo};
use cjin_tracer::Process;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

impl Cargo<'_> {
    pub(crate) fn compile_args(&self, workspace: &Path, manifest: &str, meta: &Value, mut args: Vec<String>, reason: &str,
        (listing_roots, owner): ((&[String], bool), Option<&str>))
        -> Result<(String, crate::units_untracked::UnitsUntracked, Option<Arc<cjin_rows::RunEvidence>>, cjin_runner::BuildRecords), cjin_runner::StepFault> {
        let mut records = cjin_runner::BuildRecords::default();
        let locked = self.locked(workspace);
        if locked {
            args.push("--locked".into());
        }
        let top = self.ctx.evaluator.top();
        let Some(store) = self.reads else {
            let args: Vec<_> = args.iter().map(String::as_str).collect();
            let env = self.workspace_env(workspace)?;
            let output = crate::run_cargo::run_cargo(&args, top, &env, reason, &self.bound_faults, &crate::fault_key::fault_key(workspace))
                .map_err(|e| crate::workspace_run_fault::workspace_run_fault(top, locked, e, std::time::Instant::now()))?;
            return Ok((crate::library::archives(&output, None)?, Default::default(), None, records));
        };
        let mut cleaned = BTreeSet::new();
        loop {
            let started = SystemTime::now();
            let (mut trace, explained) = self.trace_build(workspace, listing_roots, &args, reason,
                |error, seen| crate::workspace_fault::workspace_fault(top, locked, error, seen))?;
            let ended = SystemTime::now();
            let written = cjin_execution::record_written(build_writes(&trace.processes));
            self.made.lock().unwrap_or_else(|e| e.into_inner())
                .extend(written.into_iter().map(|(path, record)| (path, (ended, record))));
            trace.output = crate::library::archives(&trace.output, Some(&trace))?;
            self.ctx.evaluator.forget();
            let units = Compilation::from_output(meta, &trace.output)?;
            let mut batch = ListingBuild::for_owner(owner);
            let verified = self.verify(workspace, &units, &trace, explained, started, meta, &mut batch);
            let staged = batch.stage(self, store, listing_roots, verified.as_ref().err());
            let (missing, untracked, evidence) = verified?;
            records.reads.extend(staged.reads);
            records.writes.extend(staged.writes);
            if missing.is_empty() {
                return Ok((trace.output, untracked, Some(evidence), records));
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

fn build_writes(processes: &BTreeMap<u32, Process>) -> BTreeSet<PathBuf> {
    let unresolved = processes.values().flat_map(|process| &process.unresolved).collect();
    Artifacts::write_set(processes.values().flat_map(|process| &process.writes), &unresolved,
        crate::canonical_write::canonical_write)
}

#[cfg(all(test, unix))]
#[path = "compile_args_tests.rs"]
mod tests;
