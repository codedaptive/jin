use super::MissingReads;
use cjin_rows::Row;
use ccsrv_db::OpenMode;
use cjin_store::BuildReads;
use std::collections::BTreeSet;

impl BuildReads for MissingReads<'_> {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        let mut programs = store_text(self, || self.reads.programs(test))?;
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
        store_text(self, || self.reads.build_reads(unit, artifact))
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        write(self, |reads| reads.save_build_reads(unit, artifact, rows))
    }

    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        if self.mode == OpenMode::ReadOnly && self.written.lock().unwrap_or_else(|e| e.into_inner()).contains(unit) {
            return self.fresh.build_writes(unit);
        }
        store_text(self, || self.reads.build_writes(unit))
    }

    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        write(self, |reads| reads.save_build_writes(unit, files))?;
        if self.mode == OpenMode::ReadOnly {
            self.written.lock().unwrap_or_else(|e| e.into_inner()).insert(unit.to_string());
        }
        Ok(())
    }
}

fn write(source: &MissingReads<'_>, action: impl Fn(&dyn BuildReads) -> Result<(), String>) -> Result<(), String> {
    if source.mode == OpenMode::ReadOnly {
        return action(&source.fresh);
    }
    store_text(source, || action(source.reads))
}

fn store_text<T>(source: &MissingReads<'_>, use_store: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let mut own = None;
    source.call.or_missing(|| use_store().inspect_err(|e| own = Some(e.clone()))).map_err(|fault| own.unwrap_or(fault))
}

#[cfg(test)]
#[path = "build_reads_tests.rs"]
mod tests;
