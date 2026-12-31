use cjin_ting::TingError;
use std::process::Child;

pub(crate) fn fill_slot(
    slot: &mut Option<(Child, cjin_runner::Family)>,
    start: impl FnOnce() -> Result<(Child, cjin_runner::Family), TingError>,
) -> Result<bool, TingError> {
    if let Some((child, _)) = slot {
        if child.try_wait().map_err(|e| TingError::Other(e.to_string()))?.is_none() {
            return Ok(false);
        }
    }
    *slot = None;
    *slot = Some(start()?);
    Ok(true)
}
