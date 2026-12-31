use std::path::PathBuf;

pub fn temp_folder() -> PathBuf {
    let folder = std::env::temp_dir();
    #[cfg(unix)]
    if !folder.is_dir() {
        return PathBuf::from("/tmp");
    }
    folder
}
