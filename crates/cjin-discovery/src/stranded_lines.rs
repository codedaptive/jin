use crate::{gone_files::gone_files, MissingStore};
use cjin_cases::{folders_between, path_within, source_key, RunnerConfig};
use cjin_rows::Row;
use cjin_store::Inventories;

pub fn stranded_lines(
    current: &dyn Fn(&Row) -> String, db: &MissingStore, runner: &RunnerConfig, path: &str,
) -> Vec<(String, String)> {
    let root_path = runner.roots.iter()
        .filter(|root| path_within(&root.path, path))
        .max_by_key(|root| root.path.len())
        .map_or(path, |root| root.path.as_str());
    let mut inventories = Vec::new();
    for folder in folders_between(root_path, path) {
        inventories.extend(db.inventories_of(&source_key(&runner.name, &folder)).unwrap_or_default());
    }
    gone_files(current, db, &inventories)
}
