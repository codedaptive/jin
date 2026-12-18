use super::predicates::{all_eq, keys, values};
use super::Database;
use ccsrv_db::{text_of, Db};
use cjin_rows::Row;
use cjin_store::BuildReads;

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
        let raw = self.read("build_reads", |store| {
            let rows = store.query("crate_builds", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
            Ok(rows.first().map(|r| text_of(r, "reads")))
        }).map_err(|e| self.failure("build_reads", e))?;
        raw.as_deref().map(super::decode_rows).transpose().map_err(|e| self.failure("build_reads", e))
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.check("save_build_reads", std::time::Instant::now())?;
        let reads = super::encode_rows(rows).map_err(|e| self.failure("save_build_reads", e))?;
        self.write("save_build_reads", |store| {
            let row = values(&[("unit", unit), ("artifact", artifact), ("reads", &reads)], &[]);
            store.upsert("crate_builds", row, &keys(&["unit", "artifact"])).map(|_| ()).map_err(Db::kit)
        }).map_err(|e| self.failure("save_build_reads", e))
    }
}
