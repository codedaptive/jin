use crate::joined::joined;
use crate::plain;
use crate::units::units;
use std::io;
use std::path::{Path, PathBuf};

pub fn canonical(path: &Path, missing: fn(&io::Error) -> bool) -> io::Result<PathBuf> {
    let named = units(path.as_os_str());
    let whole = [path, path.components().as_path()];
    for part in whole.into_iter().chain(path.ancestors().skip(1)) {
        let relative = part.as_os_str().is_empty() && !named.is_empty();
        let tried = if relative { Path::new(".") } else { part };
        match tried.canonicalize() {
            Ok(real) => {
                return Ok(joined(
                    plain(&real),
                    &named[units(part.as_os_str()).len()..],
                ))
            }
            Err(error) if !missing(&error) => return Err(error),
            Err(_) => {}
        }
    }
    Ok(plain(path))
}

#[cfg(test)]
#[path = "canonical_tests.rs"]
mod tests;
