//! Each run owns a private folder beside its reports. A fork or another process
//! of this run can reuse a digest without inheriting a lock held at fork.
use super::tool_image::content_hash;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

/// The identity of the open file, including fractional modification times.
fn key(meta: &Metadata) -> String {
    format!("{}-{}-{}-{}-{}", meta.dev(), meta.ino(), meta.len(), meta.mtime(), meta.mtime_nsec())
}

/// A hit avoids reading the original on a repeated launch. The runner independently
/// verifies the installed bytes after the run, without consulting this cache.
pub(super) fn original_hash(file: &mut File, run: &Path) -> io::Result<(String, Option<Vec<u8>>)> {
    let id = key(&file.metadata()?);
    let entry = run.join(format!("original-{id}"));
    if let Ok(hash) = fs::read_to_string(&entry) {
        if hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Ok((hash, None));
        }
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let hash = content_hash(&bytes)?;
    if key(&file.metadata()?) != id {
        return Err(io::Error::other("the installed program changed during the run"));
    }
    remember(entry, &hash);
    Ok((hash, Some(bytes)))
}

/// A concurrent reader ignores a short entry. A failed write only costs a rehash.
fn remember(path: PathBuf, hash: &str) {
    if let Ok(mut out) = OpenOptions::new().write(true).create_new(true).mode(0o600).open(path) {
        let _ = out.write_all(hash.as_bytes());
    }
}
