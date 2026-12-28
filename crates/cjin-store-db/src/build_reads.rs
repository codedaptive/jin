use super::predicates::{all_eq, eq, keys, values};
use super::Database;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{text_of, Db, DbError, OpenMode};
use cjin_rows::Row;
use cjin_store::{build_time_after, BuildReads};
use std::time::SystemTime;

impl BuildReads for Database {
    fn programs(&self, test: &str) -> Result<std::collections::BTreeSet<String>, String> {
        let which = eq("test_programs", "test", test);
        self.read("programs", |store| {
            let rows = store.query("test_programs", Some(&which), &[], None, None).map_err(Db::kit)?;
            Ok(rows.iter().map(|r| text_of(r, "program")).collect())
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
        let lookup = |store: &dyn RowStore| -> Result<_, DbError> {
            let rows = store.query("crate_builds", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
            Ok(rows.first().and_then(|r| super::decode_rows(&text_of(r, "reads")).ok()))
        };
        let reads = self.read("build_reads", lookup).map_err(|e| self.failure("build_reads", e))?;
        if self.4 == OpenMode::Write && reads.is_some() {
            self.write("build_reads", |store| {
                let rows = store.query_projected("crate_builds", &["time"], Some(&which), &[], Some(1), None)
                    .map_err(Db::kit)?;
                let stored = rows.first().and_then(|row| match row.get("time") {
                    Some(TypedValue::Text(time)) => Some(time.as_str()),
                    _ => None,
                });
                let stamp = values(&[("time", &build_time_after(stored, SystemTime::now()))], &[]);
                store.update("crate_builds", stamp, &which).map_err(Db::kit)
            }).map_err(|e| self.failure("build_reads", e))?;
        }
        Ok(reads)
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.refuse_read_only("save_build_reads")?;
        self.marked()?;
        let reads = super::encode_rows(rows).map_err(|e| self.failure("save_build_reads", e))?;
        self.write("save_build_reads", |store| {
            let which = all_eq("crate_builds", &[("unit", unit), ("artifact", artifact)]);
            let stored = store.query_projected("crate_builds", &["time"], Some(&which), &[], Some(1), None)
                .map_err(Db::kit)?;
            let time = build_time_after(stored.first().map(|r| text_of(r, "time")).as_deref(), SystemTime::now());
            let row = values(&[("unit", unit), ("artifact", artifact), ("reads", &reads), ("time", &time)], &[]);
            store.upsert("crate_builds", row, &keys(&["unit", "artifact"])).map(|_| ()).map_err(Db::kit)
        }).map_err(|e| self.failure("save_build_reads", e))
    }

    fn build_writes(&self, unit: &str) -> Result<Vec<String>, String> {
        let which = eq("build_writes", "unit", unit);
        self.read("build_writes", |store| {
            let rows = store.query("build_writes", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
            Ok(rows.first().and_then(|r| serde_json::from_str::<Vec<String>>(&text_of(r, "files")).ok()).unwrap_or_default())
        }).map_err(|e| self.failure("build_writes", e))
    }

    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String> {
        self.refuse_read_only("save_build_writes")?;
        self.marked()?;
        let files = serde_json::to_string(files).map_err(|e| self.failure("save_build_writes", e))?;
        self.write("save_build_writes", |store| {
            store.upsert("build_writes", values(&[("unit", unit), ("files", &files)], &[]), &keys(&["unit"]))
                .map(|_| ()).map_err(Db::kit)
        }).map_err(|e| self.failure("save_build_writes", e))
    }
}
