use super::{program_owner::program_owner, execute, Cargo, Command, RunError, TestCase, TestKind, TestRun};
use super::kept_edited::kept_edited;
use cjin_execution::Stop;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::SystemTime;

impl Cargo<'_> {
    pub fn prebuild_selected(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, String> {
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
        self.prebuild_roots(roots, "build-timeout");
        self.outputs.lock().unwrap_or_else(|e| e.into_inner()).stage_private(self, cases)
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
        let note_fault = |fault: &str| {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(fault.to_owned());
        };
        let mut run = execute(&self.ctx, case, started, command, |trace| {
            code = trace.code;
            stop = trace.stop;
            if names.len() > 1 {
                for name in names {
                    let mut paths = BTreeSet::new();
                    for (label, reads) in trace.named {
                        if name == label || (label.len() >= 15 && name.starts_with(label)) {
                            for path in reads {
                                if let Ok(local) = super::snapshot::resolved(path).strip_prefix(self.ctx.evaluator.top()) {
                                    paths.insert(local.to_string_lossy().replace('\\', "/"));
                                }
                            }
                        }
                    }
                    named.push(paths);
                }
            }
            self.outputs.lock().unwrap_or_else(|e| e.into_inner()).register(self, cases, &launched, trace, &mut used);
            Ok(())
        }, &|program| {
            self.protected.lock().unwrap_or_else(|e| e.into_inner()).insert(program.to_owned());
        }, &|note| {
            inputs_not_known.set(true);
            if let Some(owner) = note.split_once(" (inputs not known):").and_then(|(program, _)| program_owner(program)) {
                if self.outside.lock().unwrap_or_else(|e| e.into_inner()).contains(owner) {
                    return;
                }
            }
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(note.to_owned());
        }, &note_fault).map_err(|refused| kept_edited(*refused, names, &note_fault))?;
        drop(shared);
        let new: BTreeSet<_> = used.difference(&known).cloned().collect();
        let TestKind::Cargo { root, .. } = &case.kind else { unreachable!() };
        if inputs_not_known.get() {
            if let Err(error) = self.learn_inputs(&mut run, cases, root, &new) {
                let RunError::Bounded { message, .. } = error else { return Err(error) };
                let kept = if cases.len() == 1 {
                    vec![Some(run)]
                } else {
                    Self::reported(&run, cjin_outcome::cargo_finished(&run.output, names).0)
                };
                return Err(RunError::Bounded { message, kept });
            }
        } else if !new.is_empty() {
            for item in cases { self.store.remember(&item.id, &new); }
            if let Some(kept) = self.keep_failures(&run, cases, names, root, &new) {
                return Err(kept);
            }
            self.prepare(root, &new)?;
            return Err(RunError::Learned(new.into_iter().collect()));
        }
        run.input_gap = run.gap(&mut named);
        Ok((run, code, stop))
    }
}
