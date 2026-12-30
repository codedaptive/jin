use super::build_record::BuildRecord;
use super::stored::{stored_build, stored_files, Stored};
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, MISSING};
use crate::support::predicates::{all_eq, eq, keys, values};
use crate::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, OpenMode};
use cjin_rows::Row;
use cjin_store::{build_time_after, BuildReads};
use std::time::SystemTime;

impl BuildReads for Database {
    fn programs(&self, test: &str) -> Result<std::collections::BTreeSet<String>, String> {
        let which = eq("test_programs", "test", test);
        self.read("programs", |store| {
            let rows = store.query("test_programs", Some(&which), &[], None, None).map_err(Db::kit)?;
            let mut unread = Vec::new();
            let programs = rows.iter().filter_map(|row| match row.text_in("program", "program") {
                Ok(program) => Some(program.to_owned()),
                Err(reason) => {
                    let key = vec![row.get("test").cloned(), row.get("program").cloned()];
                    unread.push(unread_stored("test_programs", key, test, MISSING, &reason));
                    None
                }
            }).collect();
            if !unread.is_empty() {
                self.meet(unread);
            }
            Ok(programs)
        }).map_err(|e| self.failure("programs", e))
    }

    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.write("learn_program", |store| {
            let row = values(&[("test", test), ("program", program)], &[]);
            store.upsert("test_programs", row, &keys(&["test", "program"])).map(|_| ()).map_err(Db::kit)
        }).map_err(|e| self.failure("learn_program", e))
    }

    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        let which = all_eq("crate_builds", &[("unit", unit), ("artifact", artifact)]);
        let lookup = |store: &dyn RowStore| stored_build(store, &which, unit, artifact, |item| self.meet(vec![item]));
        match self.read("build_reads", lookup).map_err(|e| self.failure("build_reads", e))? {
            Stored::Absent | Stored::Damaged => return Ok(None),
            Stored::Readable((reads, _)) if self.4 != OpenMode::Write => return Ok(Some(reads)),
            Stored::Readable(_) => {}
        }
        self.write("build_reads", |store| {
            let Stored::Readable((reads, previous)) = lookup(store)? else { return Ok(None) };
            let time = build_time_after(Some(&previous), SystemTime::now());
            store.update("crate_builds", values(&[("time", &time)], &[]), &which).map_err(Db::kit)?;
            Ok(Some(reads))
        }).map_err(|e| self.failure("build_reads", e))
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        save_build(self, "save_build_reads", || BuildRecord::reads(unit, artifact, rows, None))
    }

    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        self.read("build_writes", |store| {
            match stored_files(store, unit, |item| self.meet(vec![item]))? {
                Stored::Readable(files) => Ok(Some(files)),
                Stored::Absent | Stored::Damaged => Ok(None),
            }
        }).map_err(|e| self.failure("build_writes", e))
    }

    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        save_build(self, "save_build_writes", || BuildRecord::writes(unit, files))
    }
}

fn save_build<'a>(
    db: &Database, call: &str, prepare: impl FnOnce() -> Result<BuildRecord<'a>, String>,
) -> Result<(), String> {
    db.refuse_read_only(call)?;
    db.marked()?;
    let record = prepare().map_err(|e| db.failure(call, e))?;
    db.write(call, |store| record.write(store, |item| db.meet(vec![item]))).map_err(|e| db.failure(call, e))
}
