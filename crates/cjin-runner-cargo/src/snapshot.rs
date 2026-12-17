//! Identify an artifact and its location even across renames.
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Stamp {
    modified: SystemTime,
    #[cfg(unix)]
    identity: (u64, u64),
    pub(super) hash: String,
}

/// Whether `a` and `b` refer to the exact same file inode (e.g. Cargo hardlinks), guaranteeing identical bytes.
pub(super) fn same_inode(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (std::fs::metadata(a), std::fs::metadata(b)) {
            (Ok(ma), Ok(mb)) => ma.is_file() && mb.is_file() && ma.dev() == mb.dev() && ma.ino() == mb.ino(),
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (a, b);
        false
    }
}

/// Read through one handle so a rename cannot pair one file's identity with another's bytes.
pub(super) fn stamp(path: &Path) -> Option<Stamp> {
    use std::io::Read;
    if !path.is_file() {
        return None;
    }
    let mut file = std::fs::File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    Some(Stamp {
        modified: meta.modified().ok()?,
        #[cfg(unix)]
        identity: (meta.dev(), meta.ino()),
        hash: cjin_rows::blob_id(&bytes),
    })
}

/// Keep a deleted file under its real target directory even when the trace used an alias.
pub(super) fn resolved(path: &Path) -> PathBuf {
    for parent in path.ancestors() {
        if let Ok(real) = parent.canonicalize() {
            return if path == parent { real } else { real.join(path.strip_prefix(parent).unwrap()) };
        }
    }
    path.into()
}

/// Same as `resolved`, caching canonical parent directories so thousands of files under one incremental session
/// directory do not repeat `canonicalize()` on the same parent chain.
pub(super) fn resolved_cached(cache: &mut std::collections::HashMap<PathBuf, PathBuf>, path: &Path) -> PathBuf {
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return resolved(path);
    }
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return resolved(path);
    };
    let real_parent = cache.entry(parent.to_path_buf()).or_insert_with(|| resolved(parent));
    real_parent.join(name)
}

