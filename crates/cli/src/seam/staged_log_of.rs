//! staged_log_of: a run's log copied into the store, ready to seal the receipt from and publish.
//! No sibling unit test: it writes a real store. The ZIT
//! integration::run_log_path_tests::staged_log_of_stages_the_log_or_reports_the_file_error covers it.
use std::fs::OpenOptions;
use std::path::Path;

use checks::Check;
use receipts::{StagedLog, Store, TimeAnswer};

/// The log at `log` staged into `store` (`Store::stage_log_path`), with the build time `check`'s runner reads from the
/// staged copy (`runners::build_time_from_log`): read here, before anything publishes the copy, since nothing is at
/// its path afterwards. A missing file is created empty first, since a run that never started wrote none; a log that
/// exists is not opened here. A log that cannot be read, or a staged copy that cannot be written, is returned as
/// "the run's log cannot be read: <error>".
pub(crate) fn staged_log_of(store: &Store, check: &Check, log: &Path) -> Result<(StagedLog, TimeAnswer), String> {
    let staged = || {
        if !log.exists() {
            OpenOptions::new().create(true).append(true).open(log)?;
        }
        store.stage_log_path(log)
    };
    let staged = staged().map_err(|error: std::io::Error| format!("the run's log cannot be read: {error}"))?;
    let build = runners::build_time_from_log(check, staged.path());
    Ok((staged, build))
}
