use crate::{Tree, ROOT};

pub fn zone_of(tree: &Tree, file: &str) -> Option<String> {
    tree.children(ROOT).into_iter()
        .filter_map(|zone| zone.paths.iter().filter(|p| cjin_cases::path_within(p, file)).map(String::len).max().map(|n| (n, zone)))
        .max_by_key(|(n, _)| *n)
        .map(|(_, zone)| zone.id.clone())
}
