//! A test's first observation of a program schedules a retry, never an observation.
use super::{snapshot::stamp, execute, Cargo, Command, RunError, TestCase, TestKind, TestRun};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::SystemTime;

fn owner(program: &str) -> Option<&str> {
    program.rsplitn(3, '/').nth(2)
}

impl Cargo<'_> {
    /// Build the selected tests and their known products. Return the tests that may run nested builds.
    pub fn prebuild_selected(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, String> {
        self.parallel.store(jobs > 1, std::sync::atomic::Ordering::Relaxed);
        let mut roots = BTreeSet::new();
        for (case, _) in cases {
            if let TestKind::Cargo { root, .. } = &case.kind {
                roots.insert(root.clone());
                if let Some(store) = self.reads {
                    for program in store.programs(&case.id)? {
                        roots.extend(owner(&program).map(str::to_owned));
                    }
                }
            }
        }
        self.prebuild_cargo(&roots.into_iter().collect::<Vec<_>>());
        self.outputs.lock().unwrap_or_else(|e| e.into_inner()).stage_private(self, cases)
    }

    /// A changed or missing product must go through the same build as its consumer again.
    pub(super) fn prepare(&self, root: &str, programs: &BTreeSet<String>) -> Result<(), String> {
        if programs.is_empty() {
            return Ok(());
        }
        let mut roots = BTreeSet::new();
        {
            let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
            for program in programs {
                let valid = outputs.files.iter().any(|(path, (before, producer))| {
                    producer.program.as_ref() == Some(program) && stamp(path).as_ref() == Some(before)
                        && producer.stored(self, &before.hash).is_ok_and(|r| r.is_some())
                });
                if !valid {
                    roots.insert(owner(program).ok_or("invalid cargo program")?.to_owned());
                }
            }
        }
        if roots.is_empty() {
            return Ok(());
        }
        let _exclusive = self.access.write().unwrap_or_else(|e| e.into_inner());
        roots.insert(root.into());
        let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
        for r in &roots {
            builds.remove(r);
        }
        drop(builds);
        self.prebuild_cargo(&roots.into_iter().collect::<Vec<_>>());
        let builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
        for program in programs {
            if let Some(Err(e)) = builds.get(owner(program).unwrap()) {
                return Err(e.clone());
            }
        }
        drop(builds);
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        for program in programs {
            if !outputs.files.values().any(|(_, p)| p.program.as_ref() == Some(program)) {
                return Err(format!("Cargo did not report {program}"));
            }
        }
        Ok(())
    }

    /// Learn only from complete traces and confirm the compiler supplied every new program; a failure the run reported
    /// is kept when it also started a new one.
    pub(super) fn run_prepared(&self, shared: std::sync::RwLockReadGuard<'_, ()>, cases: &[&TestCase], started: SystemTime, command: Command,
        known: BTreeSet<String>, names: &[&str]) -> Result<(TestRun, Option<i32>), RunError> {
        let case = cases[0];
        let mut code = None;
        let mut used = BTreeSet::new();
        let launched = PathBuf::from(&command.program);
        let mut named = Vec::new();
        let mut run = execute(&self.ctx, case, started, command, |trace| {
            code = trace.code;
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
        })?;
        drop(shared);
        let new: BTreeSet<_> = used.difference(&known).cloned().collect();
        if new.is_empty() {
            run.input_gap = run.gap(&mut named);
            return Ok((run, code));
        }
        let TestKind::Cargo { root, .. } = &case.kind else { unreachable!() };
        self.prepare(root, &new)?;
        let failures = cjin_outcome::cargo_failures(&run.output, names);
        if let (true, Some(store)) = (failures.iter().any(Option::is_some), self.reads) {
            for item in cases {
                for program in &new {
                    store.learn_program(&item.id, program)?;
                }
            }
            let each = run.duration_ms / cases.len().max(1) as i64;
            return Err(RunError::Partial(failures.into_iter().map(|failed| failed.map(|(outcome, output)| TestRun {
                duration_ms: each, outcome, output, why: String::new(), ..run.clone()
            })).collect()));
        }
        // Only the batch knows whether a preceding attempt invalidated this trace.
        Err(RunError::Learned(new.into_iter().collect()))
    }
}
