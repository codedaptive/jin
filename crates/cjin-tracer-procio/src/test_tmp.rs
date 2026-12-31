use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) fn test_tmp(base: &Path) -> (u64, io::Result<(PathBuf, PathBuf)>) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let tmp = base.join(format!("cj-{}-{}-{n}", std::process::id(), procio::own_start()));
        match claimed(std::fs::create_dir(&tmp)) {
            Ok(false) => continue,
            Err(error) => return (n, Err(error)),
            Ok(true) => {}
        }
        match plain_path::canonical(&tmp, |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent) {
            Ok(real) => return (n, Ok((plain_path::plain(&tmp), real))),
            Err(error) => {
                let _ = std::fs::remove_dir(&tmp);
                return (n, Err(error));
            }
        }
    }
}

pub(crate) fn claimed(created: io::Result<()>) -> io::Result<bool> {
    match created {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error),
    }
}
