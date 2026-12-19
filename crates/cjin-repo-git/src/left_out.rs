use crate::{place::Place, tracked_files::tracked_files};
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn left_out_files(top: &Path) -> Result<BTreeSet<String>, String> {
    Ok(tracked_files(top)?
        .into_iter()
        .filter(|entry| entry.place == Place::LeftOut)
        .map(|entry| entry.path)
        .collect())
}
