use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn dependent_tests(path: &str, known: &BTreeMap<String, (String, bool)>, readers: BTreeSet<(String, String)>,
    held: BTreeSet<String>) -> BTreeSet<String> {
    known.iter().filter(|(_, (file, _))| file == path).map(|(test, _)| test.clone())
        .chain(readers.into_iter().map(|(test, _)| test)).chain(held).collect()
}
