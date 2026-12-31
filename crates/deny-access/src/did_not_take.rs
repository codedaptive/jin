use std::path::PathBuf;

use crate::restore_error::RestoreError;
use crate::took::Took;

#[derive(Debug)]
pub struct DidNotTake {
    pub path: PathBuf,
    pub took: Took,
    pub restore: Option<RestoreError>,
}
