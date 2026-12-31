use read_regular::PathKind;
use std::path::Path;

pub(crate) fn is_top(folder: &str, top: &Path) -> bool {
    let [folder, top] = [Path::new(folder), top].map(|path| {
        plain_path::canonical(path, |e| PathKind::from(e) == PathKind::Absent)
            .unwrap_or_else(|_| path.to_path_buf())
    });
    folder == top
}

#[cfg(test)]
#[path = "is_top_tests.rs"]
mod is_top_tests;
