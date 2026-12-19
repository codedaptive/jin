use super::MissingReads;
use cjin_rows::Row;
use cjin_store::BuildReads;
use std::collections::BTreeSet;

impl BuildReads for MissingReads<'_> {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        route(self, |reads| reads.programs(test))
    }

    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        route(self, |reads| reads.learn_program(test, program))
    }

    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        route(self, |reads| reads.build_reads(unit, artifact))
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        route(self, |reads| reads.save_build_reads(unit, artifact, rows))
    }
}

fn route<T>(source: &MissingReads<'_>, action: impl Fn(&dyn BuildReads) -> Result<T, String>) -> Result<T, String> {
    match source.call.or_missing(|| action(source.reads).map(Some))? {
        Some(value) => Ok(value),
        None => action(&source.fresh),
    }
}

#[cfg(test)]
#[path = "build_reads_tests.rs"]
mod tests;
