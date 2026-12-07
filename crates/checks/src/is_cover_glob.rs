//! Tells a glob item of `covers` from a path item.

/// True when `item` holds `*` or `?`, the two glob characters a cover item may use.
pub fn is_cover_glob(item: &str) -> bool {
    item.contains(['*', '?'])
}

#[cfg(test)]
#[path = "is_cover_glob_tests.rs"]
mod is_cover_glob_tests;
