mod diagnosis;
mod discover_picked;
mod gone_files;
mod missing_store;
mod pending_reason;

pub use discover_picked::discover_picked;
pub use missing_store::MissingStore;

use cjin_cases::RunnerConfig;
use cjin_cases::TestCase;
use cjin_diff::diff_rows;
use cjin_rows::Row;
use cjin_runner::Runner;
use cjin_store::Store;

#[derive(Default, Debug)]
pub struct Refused {
    pub failed: Vec<String>,
    pub tracer_faulted: Vec<String>,
    pub faulted: Vec<(String, String)>,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub messages: Vec<String>,
    pub findings: Vec<String>,
    pub fatal: Option<String>,
    pub store: Option<String>,
    pub visited: Vec<String>,
    pub stopped: Option<(String, String)>,
    pub bounded: Vec<String>,
}

pub fn discover_all<'a>(
    configs: &[RunnerConfig],
    select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    db: &(dyn Store + Sync),
) -> Result<(Vec<TestCase>, Vec<String>, Vec<String>, Refused), String> {
    discover_picked(configs, select, prebuild, current, db, &|_| false)
}

pub fn matching_inventory(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    Ok(db.inventories_of(source)?.into_iter().find(|inv| !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty()))
}
