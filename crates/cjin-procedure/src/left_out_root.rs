use std::collections::BTreeSet;

pub(crate) fn left_out_root(path: &str, left_out: &BTreeSet<String>, folders: &BTreeSet<String>) -> bool {
    let path = path.trim_end_matches('/');
    left_out.contains(path) || folders.contains(path)
}
