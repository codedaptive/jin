use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::saved::Saved;
use crate::kind::Kind;

pub(crate) fn deny(path: &Path, kind: Kind) -> Result<Saved, String> {
    let mode = fs::metadata(path).map_err(|e| e.to_string())?.permissions().mode() & 0o7777;
    let denied = match kind {
        Kind::File => mode & !0o444,
        Kind::Folder => mode & !0o555,
    };
    fs::set_permissions(path, Permissions::from_mode(denied)).map_err(|e| e.to_string())?;
    Ok(Saved { mode })
}
