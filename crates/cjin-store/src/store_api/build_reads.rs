use cjin_rows::Row;
use std::collections::BTreeSet;

pub trait BuildReads {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String>;
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String>;
    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String>;
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String>;
    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String>;
    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String>;
}
