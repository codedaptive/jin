use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) fn test_tmp() -> (u64, PathBuf) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let tmp = PathBuf::from(format!("/tmp/cj-{}-{n}", std::process::id()));
        match std::fs::create_dir(&tmp) {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => return (n, tmp),
            Ok(()) => {
                #[cfg(unix)]
                return (n, tmp.canonicalize().unwrap_or(tmp));
                #[cfg(not(unix))]
                return (n, tmp);
            }
        }
    }
}
