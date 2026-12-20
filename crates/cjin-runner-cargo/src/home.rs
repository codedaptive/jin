use std::path::PathBuf;

pub(super) enum Home {
    Root,
    Built { root: String, workspace: PathBuf, id: String },
    Unknown,
}

#[cfg(test)]
#[path = "home_tests.rs"]
mod tests;
