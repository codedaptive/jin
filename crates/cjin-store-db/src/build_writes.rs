use super::predicates::{eq, keys, values};
use super::Database;
use ccsrv_db::{text_of, Db};
use cjin_store::BuildWrites;

impl BuildWrites for Database {
    fn build_writes(&self, unit: &str) -> Result<Vec<String>, String> {
        if self.1 < super::BUILD_WRITES {
            return Ok(Vec::new());
        }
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
