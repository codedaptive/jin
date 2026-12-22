use std::path::PathBuf;

pub(crate) fn scratch_base(windows: bool, temp_dir: impl FnOnce() -> PathBuf) -> PathBuf {
    if windows {
        temp_dir()
    } else {
        PathBuf::from("/tmp")
    }
}
