use std::collections::BTreeMap;
use std::path::PathBuf;

pub(crate) struct SharedGroup {
    pub(crate) ids: Vec<String>,
    pub(crate) words: Vec<String>,
    pub(crate) folder: PathBuf,
    pub(crate) env: BTreeMap<String, String>,
    pub(crate) idle_secs: u64,
    pub(crate) limit_secs: Option<u64>,
}
