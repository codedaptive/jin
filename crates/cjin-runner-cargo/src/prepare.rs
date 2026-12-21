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
            if outside.contains_key(owner) {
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

    pub(super) fn prepare(&self, root: &str, programs: &BTreeSet<String>) -> Result<(), RunError> {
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
            self.rebuild_once(missing.owner, missing.program, "build-timeout", None)?;
        }
        self.rebuild_programs(roots, programs)?;
        self.check_programs(programs, &gone)
    }

    fn check_programs(&self, programs: &BTreeSet<String>, gone: &[Gone<'_>]) -> Result<(), RunError> {
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let outside = self.outside.lock().unwrap_or_else(|e| e.into_inner());
        for program in programs {
            if program_owner(program).is_some_and(|owner| outside.contains_key(owner)) {
                continue;
            }
            if !outputs.files.values().any(|(_, p)| p.program.as_ref() == Some(program)) {
                return Err(format!("Cargo did not report {program}").into());
            }
        }
        let missing = gone.iter().filter(|g| !outside.contains_key(g.owner) && !kept(&current(&outputs, g.program)))
            .collect::<Vec<_>>();
        drop(outside);
        drop(outputs);
        for missing in missing {
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "could not prepare {}: dep-info is still gone after Cargo built {} again.", missing.program, missing.owner
            ));
        }
        Ok(())
    }

    fn rebuild_programs(&self, roots: BTreeSet<String>, programs: &BTreeSet<String>) -> Result<(), String> {
        let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
        for r in &roots {
            builds.remove(r);
        }
        drop(builds);
        let mut doc_builds = self.doc_builds.lock().unwrap_or_else(|e| e.into_inner());
        for r in &roots {
            doc_builds.remove(r);
        }
        drop(doc_builds);
        self.prebuild_roots(roots, "build-timeout", None);
        let builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
        for program in programs {
            if let Some(Err(e)) = builds.get(program_owner(program).ok_or("invalid cargo program")?) {
                return Err(e.clone());
            }
        }
        Ok(())
    }
}
