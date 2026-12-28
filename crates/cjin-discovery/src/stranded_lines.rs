use crate::{gone_files::gone_files, MissingStore};
use cjin_cases::{folders_between, own_root, RunnerConfig};
use cjin_rows::Row;
use cjin_store::Inventories;

pub fn stranded_lines(
    current: &dyn Fn(&Row) -> String, db: &MissingStore, runner: &RunnerConfig, path: &str,
) -> Vec<(String, String)> {
    let prefix = format!("{}:", runner.name);
    let own = own_root(std::slice::from_ref(runner), &format!("{prefix}{path}"));
    let mut inventories = Vec::new();
    for folder in folders_between(&own[prefix.len()..], path) {
        inventories.extend(db.inventories_of(&format!("{prefix}{folder}")).unwrap_or_default());
    }
    gone_files(current, db, &inventories)
}
