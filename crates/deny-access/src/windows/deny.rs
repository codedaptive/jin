use std::path::Path;

use super::apply_deny::apply_deny;
use super::put_back::put_back;
use super::save::save;
use super::saved::Saved;
use crate::kind::Kind;

pub(crate) fn deny(path: &Path, kind: Kind) -> Result<Saved, String> {
    let saved = save(path)?;
    if let Err(e) = apply_deny(path, kind) {
        return Err(match put_back(path, &saved) {
            Ok(()) => e,
            Err(restore) => format!("{e}; restore after the failed deny also failed: {restore}"),
        });
    }
    Ok(saved)
}
