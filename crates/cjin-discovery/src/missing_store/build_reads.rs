use super::MissingStore;
use cjin_rows::Row;
use cjin_store::BuildReads;
use std::collections::BTreeSet;

impl BuildReads for MissingStore<'_> {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        Ok(self.read(|s| s.programs(test)))
    }

    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.write((), |s| s.learn_program(test, program))
    }

    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        Ok(self.read(|s| s.build_reads(unit, artifact)))
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.write((), |s| s.save_build_reads(unit, artifact, rows))
    }

    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        Ok(self.read(|s| s.build_writes(unit)))
    }

    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.write((), |s| s.save_build_writes(unit, files))
    }
}
