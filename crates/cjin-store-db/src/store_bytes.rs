use std::path::Path;

pub(super) fn store_bytes(path: &Path) -> u64 {
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    [path, Path::new(&wal)].iter().map(|file| file.metadata().map_or(0, |m| m.len())).sum()
}
