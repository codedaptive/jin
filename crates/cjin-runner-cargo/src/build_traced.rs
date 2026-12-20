use super::{build_deadline::BuildDeadline, compilation::Compilation, units_untracked::UnitsUntracked, Cargo};
use serde_json::Value;
use std::{collections::BTreeSet, path::Path, time::{Instant, SystemTime}};

impl Cargo<'_> {
    pub(super) fn build_traced(&self, workspace: &Path, meta: &Value, args: &[String], keep: &[String],
        env: &[(String, String)], reason: &str) -> Result<(String, BTreeSet<String>, UnitsUntracked), String> {
        if self.reads.is_none() {
            let args: Vec<_> = args.iter().map(String::as_str).collect();
            let output = super::run_cargo::run_cargo(&args, self.ctx.evaluator.top(), env, reason)?;
            return Ok((super::library::archives(&output, None)?, BTreeSet::new(), Default::default()));
        }
        let deadline = BuildDeadline::new(Instant::now(), cjin_runner::build_limit());
        let manifest = workspace.join("Cargo.toml").display().to_string();
        let mut cleaned = BTreeSet::new();
        loop {
            let started = SystemTime::now();
            let (mut trace, unseen) = self.trace_build(workspace, args, keep, env, reason, &deadline)?;
            trace.output = super::library::archives(&trace.output, Some(&trace))?;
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
            self.clean_packages(workspace, &manifest, &missing, reason, deadline.left(Instant::now()))?;
        }
    }
}
