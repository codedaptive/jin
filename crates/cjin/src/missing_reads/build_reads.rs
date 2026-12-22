use super::MissingReads;
use cjin_rows::Row;
use ccsrv_db::OpenMode;
use cjin_store::BuildReads;
use std::collections::BTreeSet;

impl BuildReads for MissingReads<'_> {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        let mut programs = route(self, |reads| reads.programs(test))?;
        if self.mode == OpenMode::ReadOnly {
            programs.extend(self.fresh.programs(test)?);
        }
        Ok(programs)
    }

    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        write(self, |reads| reads.learn_program(test, program))
    }

    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        if self.mode == OpenMode::ReadOnly {
            if let Some(rows) = self.fresh.build_reads(unit, artifact)? {
                return Ok(Some(rows));
            }
        }
        route(self, |reads| reads.build_reads(unit, artifact))
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        write(self, |reads| reads.save_build_reads(unit, artifact, rows))
    }
}

fn write(source: &MissingReads<'_>, action: impl Fn(&dyn BuildReads) -> Result<(), String>) -> Result<(), String> {
    if source.mode == OpenMode::ReadOnly {
        return action(&source.fresh);
    }
    route(source, action)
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
