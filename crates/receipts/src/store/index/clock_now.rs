use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use crate::directory::temp_path;

use super::layout::TMP_DIR;

pub(super) fn clock_now(base: &Path) -> Option<i128> {
    let tmp = base.join(TMP_DIR);
    let probe = temp_path(&tmp);
    let modified = fs::create_dir_all(&tmp)
        .and_then(|()| fs::write(&probe, b""))
        .and_then(|()| fs::metadata(&probe)?.modified());
    let removed = fs::remove_file(&probe);
    let modified = modified.ok().filter(|_| removed.is_ok())?;
    i128::try_from(modified.duration_since(UNIX_EPOCH).ok()?.as_nanos()).ok()
}
