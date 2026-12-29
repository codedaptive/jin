use crate::Paths;
use cjin_rows::{Row, GROUP};
use std::collections::HashMap;

/// The members of every group `rows` name, and of every group those members name, read by key from `store`: only the
/// groups the rows refer to.
pub fn groups_for<'a>(store: &dyn Paths, rows: impl IntoIterator<Item = &'a Row>)
    -> Result<HashMap<(String, String), Vec<Row>>, String> {
    let mut groups: HashMap<(String, String), Vec<Row>> = HashMap::new();
    let mut wanted: Vec<(String, String)> = rows.into_iter().filter(|r| r.kind == GROUP).map(|r| (r.name.clone(), r.hash.clone())).collect();
    while !wanted.is_empty() {
        wanted.sort();
        wanted.dedup();
        wanted.retain(|key| !groups.contains_key(key));
        let found = store.groups_of(&wanted)?;
        let next: Vec<(String, String)> = found.values().flatten().filter(|r| r.kind == GROUP).map(|r| (r.name.clone(), r.hash.clone())).collect();
        for key in wanted.drain(..) {
            groups.insert(key.clone(), found.get(&key).cloned().unwrap_or_default());
        }
        wanted = next.into_iter().filter(|key| !groups.contains_key(key)).collect();
    }
    groups.retain(|_, members| !members.is_empty());
    Ok(groups)
}
