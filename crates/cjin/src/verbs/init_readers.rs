use cjin_store::Paths;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn init_readers(db: &dyn Paths, paths: &BTreeSet<String>) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let mut out = BTreeMap::new();
    for path in paths {
        let readers: BTreeSet<String> = db.tests_for_paths(path, None)?.into_iter().map(|(test, _)| test).collect();
        if !readers.is_empty() {
            out.insert(path.clone(), readers);
        }
    }
    Ok(out)
}
