use super::{program_owner::program_owner, execute, Cargo, Command, RunError, TestCase, TestKind, TestRun};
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
                    for program in store.programs(&case.id)? {
                        roots.extend(program_owner(&program).map(str::to_owned));
                    }
                }
            }
        }
        self.prebuild_cargo(&roots.into_iter().collect::<Vec<_>>());
        self.outputs.lock().unwrap_or_else(|e| e.into_inner()).stage_private(self, cases)
    }

    /// Learn only from complete traces and confirm the compiler supplied every new program; a failure the run reported
    /// is kept when it also started a new one.
    pub(super) fn run_prepared(&self, shared: std::sync::RwLockReadGuard<'_, ()>, cases: &[&TestCase], started: SystemTime, command: Command,
        known: BTreeSet<String>, names: &[&str]) -> Result<(TestRun, Option<i32>, Option<Stop>), RunError> {
        let case = cases[0];
        let mut code = None;
        let mut stop = None;
        let mut used = BTreeSet::new();
        let launched = PathBuf::from(&command.program);
        let mut named = Vec::new();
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
            self.outputs.lock().unwrap_or_else(|e| e.into_inner()).register(self, &case.id, &launched, trace, &mut used);
            Ok(())
        }, &|program| {
            self.protected.lock().unwrap_or_else(|e| e.into_inner()).insert(program.to_owned());
        }).map_err(|refused| refused.error)?;
        drop(shared);
        let new: BTreeSet<_> = used.difference(&known).cloned().collect();
        if new.is_empty() {
            run.input_gap = run.gap(&mut named);
            return Ok((run, code, stop));
        }
        let TestKind::Cargo { root, .. } = &case.kind else { unreachable!() };
        if let Some(kept) = self.keep_failures(&run, cases, names, root, &new) {
            return Err(kept);
        }
        self.prepare(root, &new)?;
        Err(RunError::Learned(new.into_iter().collect()))
    }
}
