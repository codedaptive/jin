use super::{program_owner::program_owner, execute, Cargo, Command, RunError, TestCase, TestKind, TestRun};
use cjin_execution::{Refused, Stop};
use std::collections::BTreeSet;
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
        self.prebuild_roots(roots.clone(), "build-timeout");
        let stopped = self.builds.lock().unwrap_or_else(|e| e.into_inner()).iter()
            .filter(|(root, _)| roots.contains(*root))
            .find_map(|(_, build)| match build {
                Err(stop @ cjin_runner::RunFault::Stopped(..)) => Some(stop.clone()),
                _ => None,
            });
        if let Some(stop) = stopped {
            return Err(stop);
        }
        self.outputs.lock().unwrap_or_else(|e| e.into_inner()).stage_private(self, cases).map_err(cjin_runner::RunFault::Failed)
    }

    pub(super) fn run_prepared(&self, shared: std::sync::RwLockReadGuard<'_, ()>, cases: &[&TestCase], started: SystemTime, command: Command,
        known: BTreeSet<String>, names: &[&str]) -> Result<(TestRun, Option<i32>, Option<Stop>), RunError> {
        let case = cases[0];
        let mut code = None;
        let mut stop = None;
        let mut used = BTreeSet::new();
        let launched = PathBuf::from(&command.program);
        let mut named = Vec::new();
        let inputs_not_known = std::cell::Cell::new(false);
        let mut registration = Ok(());
        let run = execute(&self.ctx, case, started, command, |trace| {
            code = trace.code;
            stop = trace.stop;
            if names.len() > 1 {
                for name in names {
                    let mut paths = BTreeSet::new();
                    for (label, reads) in trace.named {
                        if name == label || (label.len() >= 15 && name.starts_with(label)) {
                            for path in reads {
                                if let Ok(local) = cjin_runner::resolved(path).strip_prefix(self.ctx.evaluator.top()) {
                                    paths.insert(local.to_string_lossy().replace('\\', "/"));
                                }
                            }
                        }
                    }
                    named.push(paths);
                }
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
        if let Err(error) = registration {
            return Err(Self::keep_finished(error.into(), run.ok(), cases.len(), names));
        }
        let mut run = run.map_err(|refused| Refused::into_error(*refused))?;
        drop(shared);
        let new: BTreeSet<_> = used.difference(&known).cloned().collect();
        let TestKind::Cargo { root, .. } = &case.kind else { unreachable!() };
        if inputs_not_known.get() {
            let learned = super::learned_cases::learned_cases(&run, cases, names);
            if let Err(error) = self.learn_inputs(&mut run, &learned, root, &new) {
                return Err(Self::keep_finished(error, Some(run), cases.len(), names));
            }
        } else if !new.is_empty() {
            super::remember_finished::remember_finished(&self.store, &run, cases, names, &new);
            if let Some(kept) = self.keep_failures(&run, code, cases, names, root, &new) {
                return Err(kept);
            }
            self.prepare(root, &new)?;
            return Err(RunError::Learned(new.into_iter().collect()));
        }
        run.input_gap = run.gap(&mut named);
        Ok((run, code, stop))
    }

    fn keep_finished(error: RunError, run: Option<TestRun>, count: usize, names: &[&str]) -> RunError {
        let RunError::Bounded { message, stop, fault, .. } = error else { return error };
        let Some(mut run) = run else {
            return RunError::Bounded { message, stop, kept: Vec::new(), fault };
        };
        if count == 1 && run.fault.is_none() {
            return RunError::Bounded { message, stop, kept: vec![Some(run)], fault };
        }
        let mut kept = Self::reported(&run, cjin_outcome::cargo_finished(&run.output, names).0);
        let mut left = run.fault.take();
        cjin_runner::fault_on_first(&mut kept, &mut left);
        RunError::Bounded { message, stop, kept, fault: fault.or(left) }
    }
}

#[cfg(test)]
#[path = "selection_tests.rs"]
mod tests;
