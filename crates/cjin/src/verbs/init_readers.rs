use cjin_store::Paths;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn init_readers(db: &dyn Paths, paths: &BTreeSet<String>) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    paths.iter().map(|path| {
        let readers = db.tests_for_paths(path, None)?;
        Ok((path.clone(), readers.into_iter().map(|(test, _)| test).collect()))
    }).collect()
}
