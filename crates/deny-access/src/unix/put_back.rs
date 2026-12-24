use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::saved::Saved;

pub(crate) fn put_back(path: &Path, saved: &Saved) -> Result<(), String> {
    fs::set_permissions(path, Permissions::from_mode(saved.mode)).map_err(|e| e.to_string())
}
