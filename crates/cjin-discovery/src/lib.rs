mod discover_all;
mod gone_files;
mod gone_tests;
mod keep_fatal;
mod listing_stop;
mod missing_store;
mod unlisted_at_bound;
mod unreached_roots;
pub use discover_all::discover_all;
pub use missing_store::MissingStore;

use cjin_cases::TestCase;
use cjin_diff::diff_rows;
use cjin_rows::Row;
use cjin_store::Store;

#[derive(Default, Debug)]
pub struct Refused {
    pub failed: Vec<String>,
    pub broken: Vec<(String, String)>,
    pub traced: Vec<(String, String)>,
    pub faulted: Vec<(String, String)>,
    pub pending: Vec<(TestCase, Vec<String>)>,
    pub messages: Vec<String>,
    pub findings: Vec<String>,
    pub fatal: Option<String>,
    pub store: Option<String>,
    pub visited: Vec<String>,
    pub stopped: Option<(String, String)>,
    pub needs_features_folders: std::collections::BTreeMap<String, String>,
}

pub fn matching_inventory(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
) -> Result<Option<cjin_store::StoredInventory>, String> {
    Ok(db.inventories_of(source)?.into_iter().find(|inv| {
        inv.needs_features.is_some() && !inv.rows.is_empty() && diff_rows(&inv.rows, current).is_empty()
    }))
}
