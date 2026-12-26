use crate::{place::Place, tracked_files};
use cjin_runner::RunFault;
use std::collections::BTreeSet;
use std::path::Path;

pub(super) fn left_out_files(top: &Path) -> Result<BTreeSet<String>, RunFault> {
    Ok(tracked_files(top)?
        .into_iter()
        .filter(|file| file.place == Place::LeftOut)
        .map(|file| file.path)
        .collect())
}
