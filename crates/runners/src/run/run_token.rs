use std::path::PathBuf;

#[derive(Debug)]
pub struct RunToken {
    pub(super) path: PathBuf,
    pub(super) made: Vec<PathBuf>,
}
