//! Identify an artifact and its location even across renames.
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(PartialEq, Eq)]
pub(super) struct Stamp {
    modified: SystemTime,
    #[cfg(unix)]
    identity: (u64, u64),
    pub(super) hash: String,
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

