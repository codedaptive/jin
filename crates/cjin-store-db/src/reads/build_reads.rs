use super::decode_rows::decode_rows;
use super::list_cell::list_cell;
use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_stored, Unmet, BUILT_AGAIN, MISSING, MISSING_BUILD_RECORD};
use crate::support::owner_words::owner_words;
use crate::support::predicates::{all_eq, eq, keys, values};
use crate::Database;
use ccsrv_db::persistence_kit::{RowStore, StoragePredicate, TypedValue::Text};
use ccsrv_db::{Db, DbError, OpenMode};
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
        let lookup = |store: &dyn RowStore| stored_build(self, store, &which, unit, artifact);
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
        self.refuse_read_only("save_build_reads")?;
        self.marked()?;
        let reads = super::encode_rows::encode_rows(rows).map_err(|e| self.failure("save_build_reads", e))?;
        self.write("save_build_reads", |store| {
            let which = all_eq("crate_builds", &[("unit", unit), ("artifact", artifact)]);
            let previous = match stored_build(self, store, &which, unit, artifact)? {
                Stored::Damaged => return Ok(()),
                Stored::Absent => None,
                Stored::Readable((_, time)) => Some(time),
            };
            let time = build_time_after(previous.as_deref(), SystemTime::now());
            let row = values(&[("unit", unit), ("artifact", artifact), ("reads", &reads), ("time", &time)], &[]);
            store.upsert("crate_builds", row, &keys(&["unit", "artifact"])).map(|_| ()).map_err(Db::kit)
        }).map_err(|e| self.failure("save_build_reads", e))
    }

    fn build_writes(&self, unit: &str) -> Result<Option<Vec<String>>, String> {
        self.read("build_writes", |store| {
            match stored_files(self, store, unit)? {
                Stored::Readable(files) => Ok(Some(files)),
                Stored::Absent | Stored::Damaged => Ok(None),
            }
        }).map_err(|e| self.failure("build_writes", e))
    }

    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.refuse_read_only("save_build_writes")?;
        self.marked()?;
        let files = serde_json::to_string(files).map_err(|e| self.failure("save_build_writes", e))?;
        self.write("save_build_writes", |store| {
            if let Stored::Damaged = stored_files(self, store, unit)? {
                return Ok(());
            }
            store.upsert("build_writes", values(&[("unit", unit), ("files", &files)], &[]), &keys(&["unit"]))
                .map(|_| ()).map_err(Db::kit)
        }).map_err(|e| self.failure("save_build_writes", e))
    }
}

enum Stored<T> {
    Absent,
    Damaged,
    Readable(T),
}

fn stored_build(
    db: &Database, store: &dyn RowStore, which: &StoragePredicate, unit: &str, artifact: &str,
) -> Result<Stored<(Vec<Row>, String)>, DbError> {
    let rows = store.query("crate_builds", Some(which), &[], Some(1), None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(Stored::Absent) };
    let reads = row.text_in("reads", "rows").and_then(|text| {
        decode_rows(text).map_err(|_| "its rows cannot be decoded".to_owned())
    });
    match (reads, row.text_in("time", "time")) {
        (Ok(reads), Ok(time)) => Ok(Stored::Readable((reads, time.to_owned()))),
        (reads, time) => {
            let reason = [reads.err(), time.err()].into_iter().flatten().collect::<Vec<_>>().join("; ");
            db.meet(vec![unread_build(unit, Some(artifact), &reason)]);
            Ok(Stored::Damaged)
        }
    }
}

fn stored_files(db: &Database, store: &dyn RowStore, unit: &str) -> Result<Stored<Vec<String>>, DbError> {
    let which = eq("build_writes", "unit", unit);
    let rows = store.query("build_writes", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
    let Some(row) = rows.first() else { return Ok(Stored::Absent) };
    match list_cell(row, "files", "files", |text| serde_json::from_str(text)) {
        Ok(files) => Ok(Stored::Readable(files)),
        Err(reason) => {
            db.meet(vec![unread_build(unit, None, &reason)]);
            Ok(Stored::Damaged)
        }
    }
}

fn unread_build(unit: &str, artifact: Option<&str>, reason: &str) -> Unmet {
    let mut key = vec![Some(Text(unit.into()))];
    let (table, name, meaning) = match artifact {
        Some(artifact) => {
            key.push(Some(Text(artifact.into())));
            ("crate_builds", format!("the build of {unit}"), BUILT_AGAIN)
        }
        None => ("build_writes", owner_words("build_writes", unit), MISSING_BUILD_RECORD),
    };
    unread_stored(table, key, &name, meaning, reason)
}
