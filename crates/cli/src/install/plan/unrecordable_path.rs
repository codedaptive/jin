//! `unrecordable_path`: the first path an install would place or record that the install record cannot hold.

use std::path::{Path, PathBuf};

use super::unfit_for_record::unfit_for_record;
use crate::install::InstallPlan;

/// The first of `record`, `plan.place` and each skill in order that `unfit_for_record` rejects: not valid UTF-8, or
/// its text holds a newline or a carriage return; `None` when no path is. Such a path would be written lossily or read
/// back as another entry, so the record would name a file install did not create: `install_answer` refuses the
/// install on `Some`, before any disk write.
pub(crate) fn unrecordable_path(plan: &InstallPlan, record: &Path) -> Option<PathBuf> {
    std::iter::once(record)
        .chain(plan.place.as_deref())
        .chain(plan.skills.iter().map(PathBuf::as_path))
        .find(|path| unfit_for_record(path))
        .map(Path::to_path_buf)
}
