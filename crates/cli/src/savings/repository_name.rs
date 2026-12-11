use std::path::Path;

/// The name a repository goes by in `ccjin stats` (spec s16): the last component of its top folder `top`, or `top`
/// itself when it has none (a root such as `/`).
pub fn repository_name(top: &str) -> String {
    Path::new(top).file_name().map_or(top.to_owned(), |n| n.to_string_lossy().into_owned())
}
