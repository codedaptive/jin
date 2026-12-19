use std::path::PathBuf;

pub(super) use cjin_runner::ORIGIN;

pub(super) struct Origin {
    pub commit: String,
    pub top: PathBuf,
    pub target: PathBuf,
}

#[cfg(test)]
#[path = "origin_tests.rs"]
mod tests;
