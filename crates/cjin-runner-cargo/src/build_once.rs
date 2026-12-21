use std::sync::atomic::Ordering;
use super::{compilation::Compilation, units_untracked::UnitsUntracked, Cargo};
use serde_json::Value;
use std::{collections::BTreeSet, path::Path, time::{Instant, SystemTime}};

impl Cargo<'_> {
    pub(super) fn build_once(&self, workspace: &Path, meta: &Value, args: &[String], packages: &[String],
        keep: &[String], env: &[(String, String)], reason: &str, end: Option<Instant>) -> Result<(String, BTreeSet<String>, BTreeSet<String>, UnitsUntracked), String> {
        if self.reads.is_none() {
            let args: Vec<_> = args.iter().map(String::as_str).collect();
            let output = super::run_cargo::run_cargo(&args, self.ctx.evaluator.top(), env, reason, end)?;
            return Ok((super::library::archives(&output, None)?, BTreeSet::new(), BTreeSet::new(), Default::default()));
        }
        let started = SystemTime::now();
        let (mut trace, unseen) = self.trace_build(workspace, args, packages, keep, env, reason, end)?;
        trace.output = super::library::archives(&trace.output, Some(&trace))?;
        self.ctx.evaluator.forget();
        self.epoch.fetch_add(1, Ordering::SeqCst);
        let units = Compilation::from_output(meta, &trace.output)?;
        let (missing, mut unobserved, untracked) = self.verify(&units, &trace, unseen, started, meta, workspace)?;
        if !missing.is_empty() {
            let target = Path::new(meta["target_directory"].as_str().ok_or("missing target directory")?);
            unobserved.extend(units.iter().filter(|unit| missing.contains(&unit.package))
                .map(|unit| super::key::key(&unit.message, self.ctx.evaluator.top(), target)));
        }
        Ok((trace.output, missing, unobserved, untracked))
    }
}
