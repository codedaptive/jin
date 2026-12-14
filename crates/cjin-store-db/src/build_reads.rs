//! One atomic record holds all the traced inputs of a compilation.
use super::predicates::{all_eq, keys, values};
use super::Database;
use ccsrv_db::{text_of, Db};
use cjin_rows::Row;
use cjin_store::BuildReads;

impl BuildReads for Database {
    fn programs(&self, test: &str) -> Result<std::collections::BTreeSet<String>, String> {
        let which = super::predicates::eq("test_programs", "test", test);
        self.0.read(|store| {
            let rows = store.query("test_programs", Some(&which), &[], None, None).map_err(Db::kit)?;
            Ok(rows.iter().map(|r| text_of(r, "program")).collect())
        }).map_err(|e| e.to_string())
    }

    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.0.write(|store| {
            let row = values(&[("test", test), ("program", program)], &[]);
            store.upsert("test_programs", row, &keys(&["test", "program"])).map(|_| ()).map_err(Db::kit)
        }).map_err(|e| e.to_string())
    }

    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        let which = all_eq("crate_builds", &[("unit", unit), ("artifact", artifact)]);
        let raw = self.0.read(|store| {
            let rows = store.query("crate_builds", Some(&which), &[], Some(1), None).map_err(Db::kit)?;
            Ok(rows.first().map(|r| text_of(r, "reads")))
        }).map_err(|e| e.to_string())?;
        raw.map(|text| {
            let rows: Vec<[String; 3]> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            Ok(rows.into_iter().map(|[kind, name, hash]| Row { kind, name, hash }).collect())
        }).transpose()
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        let fields: Vec<_> = rows.iter().map(|r| [&r.kind, &r.name, &r.hash]).collect();
        let reads = serde_json::to_string(&fields).map_err(|e| e.to_string())?;
        self.0.write(|store| {
            let row = values(&[("unit", unit), ("artifact", artifact), ("reads", &reads)], &[]);
            store.upsert("crate_builds", row, &keys(&["unit", "artifact"])).map(|_| ()).map_err(Db::kit)
        }).map_err(|e| e.to_string())
    }
}
