use std::collections::BTreeSet;

pub fn is_left_out(path: &str, left_out: &BTreeSet<String>) -> bool {
    left_out.contains(path) || path.match_indices('/').any(|(i, _)| left_out.contains(&path[..i]))
}
