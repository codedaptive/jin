use crate::from_units::from_units;
use crate::joined::joined;
use crate::units::units;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub(crate) fn keyed<E>(
    path: &Path,
    resolve: impl FnOnce(&Path) -> Result<PathBuf, E>,
) -> Result<PathBuf, E> {
    let Some(name) = final_name(path) else {
        return resolve(path);
    };
    let mut before = units(path.as_os_str());
    before.truncate(before.len() - units(name).len());
    let mut parent = from_units(before);
    if parent.as_os_str().is_empty() {
        parent.push(".");
    }
    Ok(joined(resolve(&parent)?, &units(name)))
}

fn final_name(path: &Path) -> Option<&OsStr> {
    path.file_name().filter(|name| {
        path.as_os_str()
            .as_encoded_bytes()
            .ends_with(name.as_encoded_bytes())
    })
}
