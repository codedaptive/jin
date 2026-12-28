use super::{build_level_rows, cargo_graph::{cargo_graph, Compilation}, learned_group::learned_group, Cargo, RunError, TestCase, TestRun};
use cjin_rows::Row;
use cjin_runner::{Ending, MetFault};
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn keep_failures(&self, run: &TestRun, code: Option<i32>, cases: &[&TestCase], names: &[&str], root: &str,
        new: &BTreeSet<String>) -> Option<RunError> {
        let failures = cjin_outcome::cargo_failures(code, &run.output, names);
        if super::nothing_to_keep::nothing_to_keep(run.fault.is_some(), &failures) {
            return None;
        }
        let mut run = run.clone();
        let learned = super::learned_cases::learned_cases(&run, cases, names);
        let preparation = self.learn_inputs(&mut run, &learned, root, new);
        let fault = run.fault.take();
        Some(Self::after_learning(&run, fault, preparation, names, failures))
    }

    pub(super) fn after_learning(
        run: &TestRun, fault: Option<MetFault>, preparation: Result<(), RunError>, names: &[&str],
        failures: Vec<Option<(String, String)>>,
    ) -> RunError {
        let mut kept = Self::reported(run, if fault.is_some() {
            cjin_outcome::cargo_finished(&run.output, names).0
        } else {
            failures
        });
        match (preparation, fault) {
            (Ok(()), Some(fault)) => RunError::unfinished(fault, kept),
            (Ok(()), None) => RunError::from(Ending::Partial).with_kept(kept),
            (Err(RunError { ending: Ending::Bounded { message, stop } | Ending::NeverStarted { message, stop },
                    faults, .. }), mut left) => {
                cjin_runner::fault_on_first(&mut kept, &mut left);
                RunError::from(Ending::Bounded { message, stop }).with_kept(kept).with_fault(faults.into_iter().next().or(left))
            }
            (Err(error), left) => Self::keep_reported(error, kept, left),
        }
    }

    pub(super) fn keep_reported(mut error: RunError, mut kept: Vec<Option<TestRun>>, mut left: Option<MetFault>) -> RunError {
        for (slot, held) in kept.iter_mut().zip(&error.kept) {
            if held.is_some() {
                *slot = None;
            }
        }
        cjin_runner::fault_on_first(&mut kept, &mut left);
        kept.resize_with(kept.len().max(error.kept.len()), || None);
        for (slot, held) in kept.iter_mut().zip(error.kept.drain(..)) {
            if held.is_some() {
                *slot = held;
            }
        }
        error.with_kept(kept).with_fault(left)
    }

    pub(super) fn reported(run: &TestRun, verdicts: Vec<Option<(String, String)>>) -> Vec<Option<TestRun>> {
        let each = run.duration_ms / verdicts.len().max(1) as i64;
        verdicts.into_iter().map(|verdict| verdict.map(|(outcome, output)| TestRun {
            reason: Some(cjin_rows::Reason::Reported), fault: None, duration_ms: each, outcome, output, why: String::new(), ..run.clone()
        })).collect()
    }

    pub(super) fn learn_inputs(&self, run: &mut TestRun, cases: &[&TestCase], root: &str, new: &BTreeSet<String>) -> Result<(), RunError> {
        learned_group(run, root, new, |program| self.program_inputs(program))?;
        if let Err(error) = self.prepare(root, new) {
            let reason = match error.fatal_line() {
                Some(line) => line,
                None => {
                    let Ending::Pending { message, .. } = error.ending else { return Err(error) };
                    message
                }
            };
            let programs = new.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!("could not prepare {programs}: {reason}"));
            return Ok(());
        }
        if let Some(store) = self.reads {
            for item in cases { self.store.learn(store, &item.id, new); }
        }
        Ok(())
    }

    fn program_inputs(&self, program: &str) -> Result<Vec<Row>, RunError> {
        let Some(owner) = super::program_owner::program_owner(program) else { return Ok(Vec::new()) };
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let producer = outputs.files.values().find(|(_, p)| p.program.as_deref() == Some(program)).map(|(stamp, p)| (stamp.hash.clone(), p.clone()));
        drop(outputs);
        if let Some((hash, producer)) = producer {
            if let Some(inputs) = self.unless_cut(owner, producer.rows(self, &hash))? {
                return Ok(inputs);
            }
            if let Some(inputs) = self.unless_cut(owner, producer.compiled(self))? {
                return Ok(inputs);
            }
        }
        let Some(meta) = self.unless_cut(owner, self.owner_meta(owner))?.flatten() else { return Ok(Vec::new()) };
        let mut rows = cargo_graph(self, &meta, owner, Compilation::Product { dev: false }, None).map(|(graph, _)| graph).unwrap_or_default();
        rows.extend(build_level_rows(&self.ctx, owner));
        Ok(rows)
    }
}

#[cfg(test)]
#[path = "kept_failures_tests.rs"]
mod tests;
