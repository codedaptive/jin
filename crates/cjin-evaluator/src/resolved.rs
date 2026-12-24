use std::path::{Path, PathBuf};

pub(super) fn resolved<'a>(real_top: &'a Result<PathBuf, String>, top: &Path) -> &'a Path {
    match real_top {
        Ok(real) => real,
        Err(error) => panic!("internal: worktree top {} was not resolved before its reads were matched (set_up was not called): {error}", top.display()),
    }
}

#[cfg(test)]
#[path = "resolved_tests.rs"]
mod tests;
