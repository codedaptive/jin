use std::path::Path;

use crate::install::Harness;

pub(crate) fn detect_harnesses(home: &Path) -> Vec<Harness> {
    Harness::ALL.into_iter().filter(|harness| home.join(harness.folder()).is_dir()).collect()
}
