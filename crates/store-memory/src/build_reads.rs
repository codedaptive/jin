use super::*;
use std::time::SystemTime;

impl BuildReads for Memory {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        self.access("programs", true, |state| Ok(state.programs.get(test).cloned().unwrap_or_default()))
    }
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.access("learn_program", false, |state| {
            state.programs.entry(test.into()).or_default().insert(program.into());
            Ok(())
        })
    }
    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        let key = (unit.into(), artifact.into());
        if !self.access("build_reads", true, |state| Ok(state.builds.contains_key(&key)))? {
            return Ok(None);
        }
        self.access("build_reads", false, |state| {
            Ok(state.builds.get_mut(&key).map(|(rows, time)| {
                *time = build_time_after(Some(time.as_str()), SystemTime::now());
                rows.clone()
            }))
        })
    }
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.access("save_build_reads", false, |state| {
            write_build_reads(state, unit, artifact, rows, |stored| build_time_after(stored, SystemTime::now()));
            Ok(())
        })
    }
    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        self.access("build_writes", true, |state| Ok(state.build_writes.get(unit).cloned()))
    }
    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.access("save_build_writes", false, |state| {
            write_build_writes(state, unit, files);
            Ok(())
        })
    }
}

#[path = "apply_builds.rs"]
mod apply_builds;
pub(super) use apply_builds::apply_builds;

fn write_build_reads(
    state: &mut State, unit: &str, artifact: &str, rows: &[Row], stamp: impl FnOnce(Option<&str>) -> String,
) -> bool {
    let key = (unit.into(), artifact.into());
    let stored = state.builds.get(&key);
    let time = stamp(stored.map(|(_, t)| t.as_str()));
    if stored.is_some_and(|(prior, at)| *at == time && prior == rows) {
        return false;
    }
    state.builds.insert(key, (rows.to_vec(), time));
    true
}

fn write_build_writes(state: &mut State, unit: &str, files: &[String]) -> bool {
    if state.build_writes.get(unit).is_some_and(|prior| prior == files) {
        return false;
    }
    state.build_writes.insert(unit.into(), files.to_vec());
    true
}

#[cfg(test)]
#[path = "build_reads_tests.rs"]
mod tests;
