use crate::joined::joined;
use crate::plain;
use crate::units::units;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn resolved<E>(
    path: &Path,
    missing: fn(&io::Error) -> bool,
    canonicalize: impl Fn(&Path) -> io::Result<PathBuf>,
    failed: impl Fn(io::Error) -> Result<(), E>,
) -> Result<(PathBuf, bool), E> {
    let mut unresolved = false;
    let named = units(path.as_os_str());
    let whole = [path, path.components().as_path()];
    for part in whole.into_iter().chain(path.ancestors().skip(1)) {
        let relative = part.as_os_str().is_empty() && !named.is_empty();
        let tried = if relative { Path::new(".") } else { part };
        match canonicalize(tried) {
            Ok(real) => {
                let rest = &named[units(part.as_os_str()).len()..];
                return Ok((joined(plain(&real), rest), unresolved));
            }
            Err(error) if missing(&error) => {}
            Err(error) => {
                failed(error)?;
                unresolved = true;
            }
        }
    }
    Ok((plain(path), unresolved))
}

#[cfg(test)]
#[path = "resolved_tests.rs"]
mod tests;
