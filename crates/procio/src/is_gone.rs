use std::io;
use std::path::Path;

pub(crate) fn is_gone(path: &Path, error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound && look_gone(path.symlink_metadata().err().as_ref())
}

fn look_gone(look: Option<&io::Error>) -> bool {
    matches!(look.map(io::Error::kind), Some(io::ErrorKind::NotFound | io::ErrorKind::NotADirectory))
}

#[cfg(test)]
#[path = "is_gone_tests.rs"]
mod tests;
