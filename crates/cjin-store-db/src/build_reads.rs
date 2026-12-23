use super::predicates::{all_eq, keys, values};
use super::Database;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{text_of, Db, DbError, OpenMode};
use cjin_rows::Row;
use cjin_store::{build_times, BuildReads};
use std::time::SystemTime;

impl BuildReads for Database {
    fn programs(&self, test: &str) -> Result<std::collections::BTreeSet<String>, String> {
        let which = super::predicates::eq("test_programs", "test", test);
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
                let stamp = values(&[("time", &build_times(SystemTime::now()).0)], &[]);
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
            let (now, _) = build_times(SystemTime::now());
            let row = values(&[("unit", unit), ("artifact", artifact), ("reads", &reads), ("time", &now)], &[]);
            store.upsert("crate_builds", row, &keys(&["unit", "artifact"])).map(|_| ()).map_err(Db::kit)
        }).map_err(|e| self.failure("save_build_reads", e))
    }
}
