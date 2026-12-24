use super::*;

impl BuildWrites for Memory {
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
