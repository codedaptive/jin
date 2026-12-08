//! staged_log_of: a run's log copied into the store, ready to seal the receipt from and publish.
//! No sibling unit test: it writes a real store. The ZIT
//! integration::run_log_path_tests::staged_log_of_stages_the_log_or_reports_the_file_error covers it, both error
//! wordings included.
use std::fs::{File, OpenOptions};
use std::io::Read;
use std::path::Path;

use checks::Check;
use receipts::{StagedLog, Store, TimeAnswer};

/// The log at `log` staged into `store` (`Store::stage_log_path`), with the build time `check`'s runner reads from the
/// staged copy (`runners::build_time_from_log`): read here, before anything publishes the copy, since nothing is at
/// its path afterwards. A missing file is created empty first, since a run that never started wrote none. The log is
/// then opened and one byte read, so a log that cannot be read (a directory, no permission, or a missing log that
/// cannot be created) is returned as "the run's log cannot be read: <error>" before staging starts; a staging failure
/// after that is the store's, returned as "the run's log cannot be staged into the store: <error>".
pub(crate) fn staged_log_of(store: &Store, check: &Check, log: &Path) -> Result<(StagedLog, TimeAnswer), String> {
    let readable = || {
        if !log.exists() {
            OpenOptions::new().create(true).append(true).open(log)?;
        }
        File::open(log)?.read(&mut [0u8; 1])
    };
    readable().map_err(|error: std::io::Error| format!("the run's log cannot be read: {error}"))?;
    let staged = store
        .stage_log_path(log)
        .map_err(|error| format!("the run's log cannot be staged into the store: {error}"))?;
    let build = runners::build_time_from_log(check, staged.path());
    Ok((staged, build))
}
