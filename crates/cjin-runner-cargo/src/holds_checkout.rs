use std::path::Path;

pub(super) fn holds_checkout(target: &Path, top: &Path) -> bool {
    let plain = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    plain(top).starts_with(plain(target))
}

#[cfg(test)]
#[path = "holds_checkout_tests.rs"]
mod tests;
