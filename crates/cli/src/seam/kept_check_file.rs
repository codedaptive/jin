//! kept_check_file: whether `ccjin init` keeps the top jin.toml, and whether git tracks it (spec s4: never
//! overwriting one).
use super::SeamError;
use runners::Absence;

/// For the top "jin.toml": `Some(tracked)` when init keeps it, `None` when init may propose one. On disk it is kept,
/// tracked when `checked_out` holds it or `absent` (`runners::absent_paths`) names it left out. Not on disk, it is
/// kept and tracked when the listing names it left out, and may be proposed otherwise (deleted, or tracked by
/// nothing). When the listing failed and `tracked_by_git`, left out and deleted cannot be told apart, so init writes
/// nothing: `SeamError::NotAvailable` jj (exit 3) when `jj_missing` (a jj folder whose jj is missing), else a broken
/// run (`SeamError::Broke`, exit 5).
pub(crate) fn kept_check_file(
    on_disk: bool,
    checked_out: &[String],
    absent: &Result<Vec<(String, Absence)>, String>,
    tracked_by_git: bool,
    jj_missing: bool,
) -> Result<Option<bool>, SeamError> {
    let left_out = absent
        .as_ref()
        .is_ok_and(|listing| listing.iter().any(|(path, absence)| path == "jin.toml" && *absence == Absence::LeftOut));
    if on_disk {
        return Ok(Some(left_out || checked_out.iter().any(|path| path == "jin.toml")));
    }
    match absent {
        Ok(_) => Ok(left_out.then_some(true)),
        Err(_) if tracked_by_git && jj_missing => Err(SeamError::NotAvailable { tool: "jj".into() }),
        Err(e) if tracked_by_git => Err(SeamError::Broke(format!(
            "jin.toml is tracked but not on disk, and the folder's absent paths could not be listed, so left out and \
             deleted cannot be told apart: {e}"
        ))),
        Err(_) => Ok(None),
    }
}
