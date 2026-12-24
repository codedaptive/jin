use std::path::Path;

use crate::deny::Deny;
use crate::did_not_take::DidNotTake;
use crate::platform::{self, Saved};
use crate::restore_error::RestoreError;
use crate::took::Took;

pub(crate) fn finish(path: &Path, saved: Saved, took: Took) -> Result<Deny, DidNotTake> {
    if took == Took::Denied {
        return Ok(Deny { path: path.to_path_buf(), saved: Some(saved) });
    }
    let restore = platform::put_back(path, &saved)
        .err()
        .map(|detail| RestoreError { path: path.to_path_buf(), detail });
    Err(DidNotTake { path: path.to_path_buf(), took, restore })
}
