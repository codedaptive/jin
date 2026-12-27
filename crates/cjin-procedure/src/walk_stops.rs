use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn walk_stops(
    nodes: &[&str],
    failures: &BTreeMap<String, Vec<(String, String)>>,
    visited: &[String],
) -> Vec<(String, String, String)> {
    let mut seen = BTreeSet::new();
    let mut stops = Vec::new();
    for &id in nodes {
        let Some(sources) = failures.get(id) else { continue };
        for (source, why) in sources {
            if seen.insert(source) {
                stops.push((id.to_owned(), source.clone(), why.clone()));
            }
        }
    }
    stops.sort_by_cached_key(|(_, source, _)| {
        visited.iter().position(|root| root == source).unwrap_or(visited.len())
    });
    stops
}
