use super::FaultLog;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub(crate) struct FileFaultLog {
    pub(crate) path: PathBuf,
}

impl FaultLog for FileFaultLog {
    fn append(&self, line: &str) -> std::io::Result<()> {
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut options = OpenOptions::new();
        options.read(true).append(true).create(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&self.path)?;
        lock_or_time_out(&file);
        file.write_all(line.as_bytes())
    }
}

fn lock_or_time_out(file: &File) {
    let until = Instant::now() + Duration::from_secs(2);
    while matches!(file.try_lock(), Err(TryLockError::WouldBlock)) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
}
