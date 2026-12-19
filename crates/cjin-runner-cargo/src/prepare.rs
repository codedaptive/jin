use super::{artifacts::Artifacts, products::Producer, program_owner::program_owner, snapshot::stamp, Cargo, RunError};
use std::collections::BTreeSet;
use std::path::PathBuf;

struct Gone<'a> {
    program: &'a str,
    owner: &'a str,
    info: PathBuf,
}

fn fault(gone: &Gone<'_>) -> RunError {
    let message = format!(
        "{}: the dep-info Cargo wrote for {} is gone. Dep-info is still gone after Cargo built {} again, so what it was built from is unknown.",
        gone.info.display(), gone.program, gone.owner
    );
    RunError::Pending {
        message: message.clone(), fault: Some(message), tracer_fault: true, tree_changed: false, retry_on_change: None,
        reads: Vec::new(),
    }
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
        for program in programs {
            let current = current(&outputs, program);
            let kept = kept(&current);
            if kept && current.iter().any(|(hash, p)| p.stored(self, hash).is_ok_and(|r| r.is_some())) {
                continue;
            }
            let owner = program_owner(program).ok_or("invalid cargo program")?;
            roots.insert(owner.to_owned());
            if !kept && !current.is_empty() {
                gone.push(Gone { program, owner, info: current[0].1.info[0].clone() });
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
        if let Some(missing) = gone.iter().find(|g| rebuilt.contains(g.owner)) {
            return Err(fault(missing));
        }
        drop(rebuilt);
        for missing in &gone {
            self.rebuild_once(missing.owner, missing.program, "build-timeout")?;
        }
        roots.insert(root.into());
        self.rebuild_programs(roots, programs)?;
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        for program in programs {
            if !outputs.files.values().any(|(_, p)| p.program.as_ref() == Some(program)) {
                return Err(format!("Cargo did not report {program}").into());
            }
        }
        if let Some(missing) = gone.iter().find(|g| !kept(&current(&outputs, g.program))) {
            return Err(fault(missing));
        }
        Ok(())
    }

    fn rebuild_programs(&self, roots: BTreeSet<String>, programs: &BTreeSet<String>) -> Result<(), String> {
        let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
        for r in &roots {
            builds.remove(r);
        }
        drop(builds);
        self.prebuild_roots(roots, "build-timeout");
        let builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
        for program in programs {
            if let Some(Err(e)) = builds.get(program_owner(program).ok_or("invalid cargo program")?) {
                return Err(super::build_message::build_message(e));
            }
        }
        Ok(())
    }
}
