//! Publish only a complete, locally signed image. The installed file is opened read-only.
use crate::signature::{signature, Signature};
use crate::sign::sign;
use crate::tool_image::content_hash;
use crate::tool_image::HARDENED;
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{symlink, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Hash the same bytes that go to codesign, even if the installed path is replaced.
pub(super) fn signed_copy(tools: &Path, name: &OsStr, mut file: File, link: bool) -> io::Result<PathBuf> {
    let run = crate::config::CONFIG.get().and_then(|c| c.reports.last()).and_then(|r| r.folder.parent())
        .ok_or_else(|| io::Error::other("missing trace folder"))?;
    let (hash, bytes) = crate::original_hash::original_hash(&mut file, run)?;
    let dir = tools.join(HARDENED).join(&hash);
    let copy = dir.join(name);
    let checksum = copy.with_added_extension("sha256");
    if copy.is_file() {
        let mut image = File::open(&copy)?;
        if copy.is_symlink()
            || image.metadata()?.permissions().mode() & 0o100 == 0
            || signature(&image, true) != Some(Signature::Plain)
        {
            return Err(io::Error::other("the cached copy has no traceable signature"));
        }
        let mut bytes = Vec::new();
        image.read_to_end(&mut bytes)?;
        let actual = content_hash(&bytes)?;
        if !fs::read_to_string(checksum).is_ok_and(|saved| saved == actual) {
            return Err(io::Error::other("the cached copy's hash is missing or does not match"));
        }
    } else {
        let bytes = match bytes {
            Some(bytes) => bytes,
            None => {
                let mut bytes = Vec::new();
                file.read_to_end(&mut bytes)?;
                if content_hash(&bytes)? != hash {
                    return Err(io::Error::other("the installed program changed during the run"));
                }
                bytes
            }
        };
        fs::create_dir_all(&dir)?;
        let stage = staging(&dir);
        let digest = stage.with_added_extension("sha256");
        let mut out = OpenOptions::new().write(true).create_new(true).mode(0o700).open(&stage)?;
        let publish = || {
            out.write_all(&bytes)?;
            drop(out);
            sign(&stage)?;
            fs::set_permissions(&stage, fs::Permissions::from_mode(0o500))?;
            let sum = content_hash(&fs::read(&stage)?)?;
            OpenOptions::new().write(true).create_new(true).mode(0o400).open(&digest)?.write_all(sum.as_bytes())?;
            fs::rename(&digest, &checksum)?;
            fs::rename(&stage, &copy)
        };
        if let Err(error) = publish() {
            let _ = fs::remove_file(stage);
            let _ = fs::remove_file(digest);
            return Err(error);
        }
    }
    if link {
        publish_link(tools, name, &copy)?;
    }
    Ok(copy)
}

/// A link is only a PATH convenience. Never replace a pinned Homebrew tool.
fn publish_link(tools: &Path, name: &OsStr, copy: &Path) -> io::Result<()> {
    let alias = tools.join(name);
    match fs::read_link(&alias) {
        Ok(current) if current == copy || !current.starts_with(tools.join(HARDENED)) => Ok(()),
        Ok(_) => {
            let stage = staging(tools);
            symlink(copy, &stage)?;
            let result = fs::rename(&stage, &alias);
            if result.is_err() {
                let _ = fs::remove_file(stage);
            }
            result
        }
        Err(_) => match symlink(copy, &alias) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            result => result,
        },
    }
}

fn staging(dir: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    dir.join(format!(".sign-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)))
}
