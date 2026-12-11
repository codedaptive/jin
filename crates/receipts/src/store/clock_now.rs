use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use crate::directory::temp_path;

use super::layout::TMP;

/// The file system's clock now, in nanoseconds since the Unix epoch: the modification time of a probe file written in
/// `<base>/tmp/` (made when missing), then removed. It is the clock the directory files' stamps come from, which the
/// system clock need not match tick for tick. The probe is named by `temp_path`, so a probe a killed process leaves is
/// swept by the next `open_store`. It is taken only on a path that saves the index (`update_index` with no previous
/// index, or when an entry changed), so a load that saves nothing writes no probe. `None` when the probe cannot be
/// written, read or removed, or its time is before the epoch.
pub(super) fn clock_now(base: &Path) -> Option<i128> {
    let tmp = base.join(TMP);
    let probe = temp_path(&tmp);
    let modified = fs::create_dir_all(&tmp)
        .and_then(|()| fs::write(&probe, b""))
        .and_then(|()| fs::metadata(&probe)?.modified());
    let removed = fs::remove_file(&probe);
    let modified = modified.ok().filter(|_| removed.is_ok())?;
    i128::try_from(modified.duration_since(UNIX_EPOCH).ok()?.as_nanos()).ok()
}
