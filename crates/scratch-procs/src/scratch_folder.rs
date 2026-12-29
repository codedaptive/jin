use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::isolated::isolated;

pub(crate) fn scratch_folder(own: &Path, folder: &Path) -> Result<Option<PathBuf>, String> {
    let own = plain_path::canonical(own, |_| false)
        .map_err(|e| format!("cannot resolve {}: {e}", own.display()))?;
    let folder = match plain_path::canonical(folder, |_| false) {
        Ok(folder) => folder,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("cannot resolve {}: {e}", folder.display())),
    };
    let shared = shared_state()?;
    if !isolated(&own, &folder, &shared) {
        return Err(format!(
            "refusing folder {}: it must lie below {} and apart from the shared Ting state {}",
            folder.display(),
            own.display(),
            shared.display()
        ));
    }
    Ok(Some(folder))
}

fn shared_state() -> Result<PathBuf, String> {
    let raw = match std::env::var_os("CCTING_STATE_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join(".local/state/ccting"))
            .ok_or("HOME is not set, so the shared Ting state is unknown")?,
    };
    Ok(plain_path::canonical(&raw, |_| false).unwrap_or(raw))
}
