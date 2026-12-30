use super::{program_owner::program_owner, execute, Cargo, Command, RunError, TestCase, TestKind, TestRun};
use cjin_runner::Ending;
use cjin_execution::{Refused, Stop};
use std::collections::BTreeSet;
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::time::SystemTime;

impl Cargo<'_> {
    pub fn prebuild_selected(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, cjin_runner::RunFault> {
        self.parallel.store(jobs > 1, std::sync::atomic::Ordering::Relaxed);
        let mut roots = BTreeSet::new();
        for (case, _) in cases {
            if let TestKind::Cargo { root, .. } = &case.kind {
                roots.insert(root.clone());
                if let Some(store) = self.reads {
                    for program in self.store.programs(store, &case.id) {
                        roots.extend(program_owner(&program).map(str::to_owned));
                    }
                }
            }
        }
        let batches = self.prebuild_roots(roots.clone(), "build-timeout", crate::BuildFor::Run);
        let stopped = self.builds.lock().unwrap_or_else(|e| e.into_inner()).iter()
            .filter(|(root, _)| roots.contains(*root))
            .find_map(|(_, build)| match build {
                Err(cjin_runner::StepFault::Run(stop @ cjin_runner::RunFault::Stopped(..))) => Some(stop.clone()),
                _ => None,
            });
        if let Some(stop) = stopped {
            return Err(stop);
        }
        let exclusive = self.outputs.lock().unwrap_or_else(|e| e.into_inner()).stage_private(self, cases).map_err(cjin_runner::RunFault::Failed)?;
        if !batches.is_empty() {
            self.store.prebuilt.lock().unwrap_or_else(|e| e.into_inner()).extend(batches);
        }
        Ok(exclusive)
    }

    pub(super) fn run_prepared(&self, shared: std::sync::RwLockReadGuard<'_, ()>, cases: &[&TestCase], started: SystemTime, command: Command,
        (known, records): (&BTreeSet<String>, &mut cjin_runner::BuildRecords), names: &[&str]) -> Result<(TestRun, Option<i32>, Option<Stop>), RunError> {
        let case = cases[0];
        let mut code = None;
        let mut stop = None;
        let mut used = BTreeSet::new();
        let launched = PathBuf::from(&command.program);
        let mut named = Vec::new();
        let inputs_not_known = std::cell::Cell::new(false);
        let mut registration = Ok(());
        let mut failures = Vec::new();
        let run = execute(&self.ctx, case, started, command, |trace| {
            code = trace.code;
            stop = trace.stop;
            failures = Self::refused_failures(code, stop, trace.output, names);
            if !trace.named.is_empty() {
                named = super::case_reads::case_reads(
                    trace.named, names, self.ctx.evaluator.top(), trace.reads, trace.failed_reads, trace.kinds,
                )?;
            }
            registration = self.outputs.lock().unwrap_or_else(|e| e.into_inner()).register(self, cases, &launched, trace, &mut used);
            Ok(())
        }, &|program| {
            self.protected.lock().unwrap_or_else(|e| e.into_inner()).insert(program.to_owned());
        }, &|note| {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(note.to_owned());
            inputs_not_known.set(true);
        }, &|fault| {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(fault.to_owned());
        });
        let mut run = match (run, registration) {
            (Ok(run), Ok(())) => run,
            (Ok(run), Err(error)) => return Err(Self::keep_finished(error.into(), run, cases.len(), names)),
            (Err(refused), registration) => return Err(Self::keep_refused(*refused, registration, failures)),
        };
        drop(shared);
        let new: BTreeSet<_> = used.difference(known).cloned().collect();
        let TestKind::Cargo { root, .. } = &case.kind else { unreachable!() };
        if inputs_not_known.get() {
            let learned = super::learned_cases::learned_cases(&run, cases, names);
            if let Err(error) = self.learn_inputs(&mut run, &learned, root, (&new, records)) {
                let fault = run.fault.take();
                return Err(Self::after_learning(&run, fault, Err(error), names, cjin_outcome::cargo_failures(code, &run.output, names)));
            }
        } else if !new.is_empty() {
            match self.keep_failures(&mut run, code, cases, names, root, (&new, &mut *records)) {
                ControlFlow::Break(error) => return Err(error),
                ControlFlow::Continue(true) => {}
                ControlFlow::Continue(false) => {
                    self.prepare(root, &new, records)?;
                    return Err(RunError::from(Ending::Learned(new.into_iter().collect())));
                }
            }
        }
        run.input_gap = run.gap(&mut named);
        Ok((run, code, stop))
    }

    fn refused_failures(code: Option<i32>, stop: Option<Stop>, output: &str, names: &[&str]) -> Vec<Option<(String, String)>> {
        match (code, stop) {
            (None, Some(Stop::Cut(_))) => cjin_outcome::cargo_finished(output, names).0.into_iter()
                .map(|verdict| verdict.filter(|(outcome, _)| outcome == "fail")).collect(),
            (Some(exit), _) if exit != 0 => cjin_outcome::cargo_failures(code, output, names),
            _ => Vec::new(),
        }
    }

    fn keep_refused(mut refused: Refused, registration: Result<(), cjin_runner::StepFault>, failures: Vec<Option<(String, String)>>) -> RunError {
        let kept = match refused.launched.take() {
            Some(ran) if failures.iter().any(Option::is_some) => {
                Self::reported(&TestRun { rows: refused.inputs.clone(), ..ran }, failures)
            }
            _ => vec![None; failures.len()],
        };
        let mut error = refused.into_error();
        if let Err(step) = registration {
            let registered = RunError::from(step);
            let promote = match (&registered.ending, &error.ending) {
                (Ending::Bounded { .. }, Ending::Fatal(_) | Ending::Bounded { .. }) => false,
                (Ending::Bounded { stop: cjin_runner::StopKind::Bound, .. }, Ending::Pending { unkept, fault, .. }) => {
                    unkept.is_none() && fault.is_none() && error.faults.is_empty()
                }
                _ => true,
            };
            if promote {
                error.ending = registered.ending;
                error.faults.splice(..0, registered.faults);
            }
        }
        Self::keep_reported(error, kept, None)
    }

    fn keep_finished(error: RunError, mut run: TestRun, count: usize, names: &[&str]) -> RunError {
        let (mut kept, mut left) = if count == 1 && run.fault.is_none() {
            (vec![Some(run)], None)
        } else {
            (Self::reported(&run, cjin_outcome::cargo_finished(&run.output, names).0), run.fault.take())
        };
        match error.ending {
            Ending::Bounded { message, stop } => {
                cjin_runner::fault_on_first(&mut kept, &mut left);
                RunError::from(Ending::Bounded { message, stop }).with_kept(kept).with_fault(error.faults.into_iter().next().or(left))
            }
            _ => Self::keep_reported(error, kept, left),
        }
    }
}

#[cfg(test)]
#[path = "selection_tests.rs"]
mod tests;
