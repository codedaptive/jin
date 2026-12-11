use std::fs::{self, OpenOptions};
use std::hash::{BuildHasher, RandomState};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::run_token::{RunToken, RUN_TOKEN_LINE};
use super::run_token_name::run_token_name;

const ATTEMPTS: u32 = 8;

impl RunToken {
    pub fn make(folder: &Path) -> Result<RunToken, String> {
        let pid = process::id();
        let folder = std::path::absolute(folder).map_err(|error| {
            format!("could not make the run token {}: {error}", folder.join(run_token_name(pid, 0)).display())
        })?;
        let mut made: Vec<PathBuf> = Vec::new();
        let mut path = folder.join(run_token_name(pid, random(0)));
        let mut last = io::Error::from(ErrorKind::AlreadyExists);
        for attempt in 0..ATTEMPTS {
            path = folder.join(run_token_name(pid, random(attempt)));
            let missing = missing_folders(&folder);
            if missing.len() > made.len() {
                made = missing;
            }
            match fs::create_dir_all(&folder).and_then(|()| write_new(&path)) {
                Ok(()) => return Ok(RunToken { path, made }),
                Err(error) if matches!(error.kind(), ErrorKind::AlreadyExists | ErrorKind::NotFound) => last = error,
                Err(error) => {
                    last = error;
                    break;
                }
            }
        }
        for folder in &made {
            let _ = fs::remove_dir(folder);
        }
        Err(format!("could not make the run token {}: {last}", path.display()))
    }
}

fn missing_folders(folder: &Path) -> Vec<PathBuf> {
    folder.ancestors().take_while(|path| !path.exists()).map(Path::to_path_buf).collect()
}

fn write_new(path: &Path) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    file.write_all(RUN_TOKEN_LINE.as_bytes()).inspect_err(|_| {
        let _ = fs::remove_file(path);
    })
}

fn random(attempt: u32) -> u128 {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let half = |salt: u8| RandomState::new().hash_one((salt, process::id(), nanos, count, attempt));
    (u128::from(half(0)) << 64) | u128::from(half(1))
}
