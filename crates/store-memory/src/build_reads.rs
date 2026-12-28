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
            let key = (unit.into(), artifact.into());
            let time = build_time_after(state.builds.get(&key).map(|(_, t)| t.as_str()), SystemTime::now());
            state.builds.insert(key, (rows.to_vec(), time));
            Ok(())
        })
    }
    fn build_writes(&self, unit: &str) -> Result<Vec<String>, String> {
        self.access("build_writes", true, |state| Ok(state.build_writes.get(unit).cloned().unwrap_or_default()))
    }
    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.access("save_build_writes", false, |state| {
            state.build_writes.insert(unit.into(), files.to_vec());
            Ok(())
        })
    }
}

#[cfg(test)]
#[path = "build_reads_tests.rs"]
mod tests;
