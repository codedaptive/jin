use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Once;

pub(crate) fn test_tmp(base: &Path) -> (u64, io::Result<(PathBuf, PathBuf)>) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    static SWEPT: Once = Once::new();
    SWEPT.call_once(|| procio::sweep_temp(base, "cj-", 3));
    loop {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let tmp = base.join(format!("cj-{}-{}-{n}", std::process::id(), procio::own_start()));
        match claimed(std::fs::create_dir(&tmp)) {
            Ok(false) => continue,
            Err(error) => return (n, Err(error)),
            Ok(true) => {}
        }
        #[cfg(unix)]
        let real = tmp.canonicalize().unwrap_or_else(|_| tmp.clone());
        #[cfg(not(unix))]
        let real = tmp.clone();
        return (n, Ok((tmp, real)));
    }
}

pub(crate) fn claimed(created: io::Result<()>) -> io::Result<bool> {
    match created {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error),
    }
}
