use super::{build_level_rows, cargo_graph::{cargo_graph, Compilation}, learned_group::learned_group, Cargo, RunError, TestCase, TestRun};
use cjin_rows::Row;
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn keep_failures(&self, run: &TestRun, code: Option<i32>, cases: &[&TestCase], names: &[&str], root: &str,
        new: &BTreeSet<String>) -> Option<RunError> {
        let failures = cjin_outcome::cargo_failures(code, &run.output, names);
        if failures.iter().all(Option::is_none) {
            return None;
        }
        let mut run = run.clone();
        let preparation = self.learn_inputs(&mut run, cases, root, new);
        let kept = Self::reported(&run, failures);
        Some(match preparation {
            Err(RunError::Bounded { message, stop, fault, .. }) => RunError::Bounded { message, stop, kept, fault },
            Err(error) => error,
            Ok(()) => RunError::Partial(kept),
        })
    }

    pub(super) fn reported(run: &TestRun, verdicts: Vec<Option<(String, String)>>) -> Vec<Option<TestRun>> {
        let each = run.duration_ms / verdicts.len().max(1) as i64;
        verdicts.into_iter().map(|verdict| verdict.map(|(outcome, output)| TestRun {
            reason: Some(cjin_runner::Reason::Reported), duration_ms: each, outcome, output, why: String::new(), ..run.clone()
        })).collect()
    }

    pub(super) fn learn_inputs(&self, run: &mut TestRun, cases: &[&TestCase], root: &str, new: &BTreeSet<String>) -> Result<(), RunError> {
        learned_group(run, root, new, |program| self.program_inputs(program))?;
        if let Err(error) = self.prepare(root, new) {
            let reason = match error {
                RunError::Pending { message, .. } | RunError::Fatal(message) => message,
                other => return Err(other),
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
