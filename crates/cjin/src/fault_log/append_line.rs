use std::fs::{create_dir_all, OpenOptions, TryLockError};
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

pub(crate) fn append_line(path: &Path, line: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut options = OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    options.mode(0o600);
    #[cfg(windows)]
    options.write(true);
    let mut file = options.open(path).map_err(|e| e.to_string())?;
    let deadline = Instant::now() + Duration::from_secs(2);
    while let Err(TryLockError::WouldBlock) = file.try_lock() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        std::thread::sleep(left.min(Duration::from_millis(20)));
    }
    file.write_all(format!("{line}\n").as_bytes()).map_err(|e| e.to_string())
}
