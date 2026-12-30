use std::collections::BTreeSet;
use std::path::Path;

pub trait GitView: Sync {
    fn names(&self, folder: &Path) -> Result<BTreeSet<String>, String>;
}
