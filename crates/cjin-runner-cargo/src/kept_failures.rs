use super::{build_level_rows, cargo_graph::{cargo_graph, Compilation}, learned_group::learned_group, Cargo, RunError, TestCase, TestRun};
use super::member_run::member_run;
use super::producer_error::ProducerError;
use cjin_rows::Row;
use cjin_runner::{Ending, MetFault};
use std::collections::BTreeSet;
use std::ops::ControlFlow;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn keep_failures(&self, run: &mut TestRun, code: Option<i32>, cases: &[&TestCase], names: &[&str], root: &str,
        new: (&BTreeSet<String>, &mut cjin_runner::BuildRecords)) -> ControlFlow<RunError, bool> {
        Self::keep_failures_with(run, code, cases, names, |run, learned| self.learn_inputs(run, learned, root, new))
    }

    fn keep_failures_with(run: &mut TestRun, code: Option<i32>, cases: &[&TestCase], names: &[&str],
        learn: impl FnOnce(&mut TestRun, &[&TestCase]) -> Result<BTreeSet<String>, RunError>,
    ) -> ControlFlow<RunError, bool> {
        let failures = cjin_outcome::cargo_failures(code, &run.output, names);
        let nothing = super::nothing_to_keep::nothing_to_keep(run.fault.is_some(), &failures);
        let learned = super::learned_cases::learned_cases(run, cases, names);
        let preparation = learn(run, &learned);
        match &preparation {
            Ok(untold) if !untold.is_empty() && run.fault.is_none() => return ControlFlow::Continue(true),
            Ok(_) if nothing => return ControlFlow::Continue(false),
            _ => {}
        }
        let fault = run.fault.take();
        ControlFlow::Break(Self::after_learning(run, fault, preparation.map(|_| ()), names, failures))
    }

    pub(super) fn after_learning(
        run: &TestRun, fault: Option<MetFault>, preparation: Result<(), RunError>, names: &[&str],
        failures: Vec<Option<(String, String)>>,
    ) -> RunError {
        let mut kept = Self::reported(run, if fault.is_some() && preparation.is_ok() {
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
        let members = verdicts.len();
        verdicts.into_iter().map(|verdict| verdict.map(|(outcome, output)| TestRun {
            reason: Some(cjin_rows::Reason::Reported), fault: None, outcome, output, why: String::new(), ..member_run(run, members)
        })).collect()
    }

    pub(super) fn learn_inputs(&self, run: &mut TestRun, cases: &[&TestCase], root: &str,
        (new, records): (&BTreeSet<String>, &mut cjin_runner::BuildRecords)) -> Result<BTreeSet<String>, RunError> {
        self.learn_inputs_with(run, cases, root, new, |program| self.program_inputs(program),
            |told| self.prepare(root, told, records))
    }

    fn learn_inputs_with(&self, run: &mut TestRun, cases: &[&TestCase], root: &str, new: &BTreeSet<String>,
        inputs: impl FnMut(&str) -> Result<Option<Vec<Row>>, RunError>,
        prepare: impl FnOnce(&BTreeSet<String>) -> Result<(), RunError>,
    ) -> Result<BTreeSet<String>, RunError> {
        let untold = learned_group(run, root, new, inputs, || cjin_execution::widest_cover(&self.ctx)
            .map_err(|fault| cjin_execution::cover_fault(fault, None).error))?;
        if !untold.is_empty() {
            let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
            let notes = untold.iter().map(|program| {
                let path = outputs.files.iter().find(|(_, (_, p))| p.program.as_ref() == Some(program))
                    .map_or_else(|| Path::new(program), |(path, _)| path.as_path());
                super::untold_note::untold_note(&[path], cases)
            }).collect::<Vec<_>>();
            drop(outputs);
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).extend(notes);
        }
        let told = new - &untold;
        if told.is_empty() {
            return Ok(untold);
        }
        if let Err(error) = prepare(&told) {
            let reason = match error.fatal_line() {
                Some(_) if untold.is_empty() => return Err(error),
                Some(line) => line,
                None => {
                    let Ending::Pending { message, .. } = error.ending else { return Err(error) };
                    message
                }
            };
            let programs = told.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!("could not prepare {programs}: {reason}"));
            return Ok(untold);
        }
        for item in cases {
            match self.reads {
                Some(store) => self.store.learn(store, &item.id, &told),
                None => self.store.remember(&item.id, &told),
            }
        }
        Ok(untold)
    }

    fn program_inputs(&self, program: &str) -> Result<Option<Vec<Row>>, RunError> {
        let Some(owner) = super::program_owner::program_owner(program) else { return Ok(None) };
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let producer = outputs.files.values().find(|(_, p)| p.program.as_deref() == Some(program)).map(|(stamp, p)| (stamp.hash.clone(), p.clone()));
        drop(outputs);
        if let Some((hash, producer)) = producer {
            for result in std::iter::once(producer.rows(self, &hash)).chain(std::iter::once_with(|| producer.compiled(self))) {
                if matches!(result, Err(ProducerError::DepInfoGone(_))) {
                    return Ok(None);
                }
                if let Some(inputs) = self.unless_cut(owner, result)? {
                    return Ok(Some(inputs));
                }
            }
        }
        let Some(meta) = self.unless_cut(owner, self.owner_meta(owner))?.flatten() else { return Ok(None) };
        let Ok((mut rows, _)) = cargo_graph(self, &meta, owner, Compilation::Product { dev: false }, None) else { return Ok(None) };
        rows.extend(build_level_rows(&self.ctx, owner));
        Ok(Some(rows))
    }
}

#[cfg(test)]
#[path = "kept_failures_tests.rs"]
mod tests;
