use std::collections::{BTreeMap, BTreeSet, HashMap};

pub(crate) fn file_estimates(
    roots: &BTreeMap<String, String>,
    files: &BTreeMap<String, String>,
    read: impl FnOnce(&[(String, String)]) -> Result<HashMap<(String, String), i64>, String>,
) -> Result<HashMap<(String, String), i64>, String> {
    let keys: BTreeSet<(String, String)> = roots
        .iter()
        .filter_map(|(id, source)| Some((source.clone(), files.get(id)?.clone())))
        .collect();
    if keys.is_empty() {
        return Ok(HashMap::new());
    }
    read(&keys.into_iter().collect::<Vec<_>>())
}
