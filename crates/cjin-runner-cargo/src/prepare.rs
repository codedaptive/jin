use super::{artifacts::Artifacts, products::Producer, program_owner::program_owner, snapshot::stamp, Cargo, RunError};
use std::collections::BTreeSet;

struct Gone<'a> {
    program: &'a str,
    owner: &'a str,
}

fn current<'a>(outputs: &'a Artifacts, program: &str) -> Vec<(&'a str, &'a Producer)> {
    outputs.files.iter().filter_map(|(path, (before, producer))| {
        (producer.program.as_deref() == Some(program) && stamp(path).as_ref() == Some(before))
            .then_some((before.hash.as_str(), producer))
    }).collect()
}

fn kept(current: &[(&str, &Producer)]) -> bool {
    current.iter().any(|(_, producer)| producer.info.iter().any(|path| path.is_file()))
}

impl Cargo<'_> {
    fn stale_programs<'a>(&self, programs: &'a BTreeSet<String>) -> Result<(BTreeSet<String>, Vec<Gone<'a>>), String> {
        let mut roots = BTreeSet::new();
        let mut gone = Vec::new();
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let outside = self.outside.lock().unwrap_or_else(|e| e.into_inner());
        for program in programs {
            let owner = program_owner(program).ok_or("invalid cargo program")?;
            if outside.contains(owner) {
                continue;
            }
            let current = current(&outputs, program);
            let kept = kept(&current);
            if kept && current.iter().any(|(hash, p)| p.stored(self, hash).is_ok_and(|r| r.is_some())) {
                continue;
            }
            roots.insert(owner.to_owned());
            if !kept && !current.is_empty() {
                gone.push(Gone { program, owner });
            }
        }
        Ok((roots, gone))
    }

    pub(super) fn prepare(&self, root: &str, programs: &BTreeSet<String>, records: &mut cjin_runner::BuildRecords) -> Result<(), RunError> {
        if programs.is_empty() {
            return Ok(());
        }
        let (mut roots, gone) = self.stale_programs(programs)?;
        if roots.is_empty() {
            return Ok(());
        }
        let _exclusive = self.access.write().unwrap_or_else(|e| e.into_inner());
        let rebuilt = self.rebuilt.lock().unwrap_or_else(|e| e.into_inner());
        roots.retain(|owner| !rebuilt.contains(owner));
        if roots.is_empty() {
            return Ok(());
        }
        if !rebuilt.contains(root) {
            roots.insert(root.into());
        }
        drop(rebuilt);
        for missing in &gone {
            self.rebuild_once(missing.owner, missing.program, "build-timeout")
                .inspect_err(|_| { self.bound_faults.pass(missing.owner, root); })?;
        }
        self.rebuild_programs(root, roots, programs, records)?;
        self.check_programs(programs, &gone)
    }

    fn check_programs(&self, programs: &BTreeSet<String>, gone: &[Gone<'_>]) -> Result<(), RunError> {
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let outside = self.outside.lock().unwrap_or_else(|e| e.into_inner());
        for program in programs {
            if program_owner(program).is_some_and(|owner| outside.contains(owner)) {
                continue;
            }
            if !outputs.files.values().any(|(_, p)| p.program.as_ref() == Some(program)) {
                return Err(format!("Cargo did not report {program}").into());
            }
        }
        for missing in gone.iter().filter(|g| !outside.contains(g.owner) && !kept(&current(&outputs, g.program))) {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "could not prepare {}: dep-info is still gone after Cargo built {} again.", missing.program, missing.owner
            ));
        }
        Ok(())
    }

    fn rebuild_programs(&self, root: &str, roots: BTreeSet<String>, programs: &BTreeSet<String>,
        records: &mut cjin_runner::BuildRecords) -> Result<(), cjin_runner::StepFault> {
        let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
        for r in &roots {
            builds.remove(r);
        }
        drop(builds);
        super::append_builds::append_builds(records, self.prebuild_roots(roots, "build-timeout", crate::BuildFor::Run));
        let builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
        for program in programs {
            let owner = program_owner(program).ok_or_else(|| "invalid cargo program".to_owned())?;
            if let Some(Err(e)) = builds.get(owner) {
                self.bound_faults.pass(owner, root);
                return Err(e.clone());
            }
        }
        Ok(())
    }
}
