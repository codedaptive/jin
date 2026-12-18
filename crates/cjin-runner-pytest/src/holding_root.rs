use cjin_cases::{normal_path, path_within, TestRoot};

pub(crate) fn holding_root(roots: &[TestRoot], target: &str) -> String {
    let target = normal_path(target);
    roots.iter()
        .map(|root| normal_path(&root.path))
        .filter(|path| path_within(path, &target))
        .max_by_key(String::len)
        .unwrap_or(target)
}
