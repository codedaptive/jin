use std::path::PathBuf;

pub struct StateTemp {
    #[cfg_attr(not(unix), allow(dead_code))]
    pub(crate) dir: tempfile::TempDir,
    pub(crate) path: PathBuf,
}
