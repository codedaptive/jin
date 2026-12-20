use cjin_cases::{normal_path, path_join, path_within};

pub(crate) fn swift_listing_root(root: &str, file: &str) -> String {
    let tests = path_join(&normal_path(root), "Tests");
    if !path_within(&tests, file) {
        return file.to_string();
    }
    match file[tests.len()..].trim_start_matches('/').split_once('/') {
        Some((name, rest)) if !rest.is_empty() => path_join(&tests, name),
        _ => file.to_string(),
    }
}
