use std::path::Path;

use crate::did_not_take::DidNotTake;
use crate::took::Took;

pub(crate) fn refused(path: &Path, took: Took) -> DidNotTake {
    DidNotTake { path: path.to_path_buf(), took, restore: None }
}
