use super::*;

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
        self.access("build_reads", true, |state| Ok(state.builds.get(&(unit.into(), artifact.into())).cloned()))
    }
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.access("save_build_reads", false, |state| {
            state.builds.insert((unit.into(), artifact.into()), rows.to_vec());
            Ok(())
        })
    }
}
