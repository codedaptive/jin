//! staged_log_of: a run's log copied into the store, ready to seal the receipt from and publish.
//! No sibling unit test: it writes a real store. The ZIT
//! integration::run_log_path_tests::staged_log_of_stages_the_log_or_reports_the_file_error covers it, both error
//! wordings included.
use std::fs::OpenOptions;
use std::path::Path;

use checks::Check;
use receipts::{StageLogError, StagedLog, Store, TimeAnswer};

/// The log at `log` staged into `store` (`Store::stage_log_path`), with the build time `check`'s runner reads from the
/// staged copy (`runners::build_time_from_log`): read here, before anything publishes the copy, since nothing is at
/// its path afterwards. A missing file is created empty first, since a run that never started wrote none; a failure
/// to create it is "the run's log cannot be read: <error>". A staging failure is worded by the side
/// `stage_log_path` tags it with (`StageLogError`): the log's side (`Source`: a directory, no permission) is
/// "the run's log cannot be read: <error>"; the store's side (`Store`), or an untagged error, is
/// "the run's log cannot be staged into the store: <error>".
pub(crate) fn staged_log_of(store: &Store, check: &Check, log: &Path) -> Result<(StagedLog, TimeAnswer), String> {
    if !log.exists() {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .map_err(|error| format!("the run's log cannot be read: {error}"))?;
    }
    let staged = store.stage_log_path(log).map_err(|error| {
        match error.get_ref().and_then(|e| e.downcast_ref::<StageLogError>()) {
            Some(StageLogError::Source(_)) => format!("the run's log cannot be read: {error}"),
            _ => format!("the run's log cannot be staged into the store: {error}"),
        }
    })?;
    let build = runners::build_time_from_log(check, staged.path());
    Ok((staged, build))
}
