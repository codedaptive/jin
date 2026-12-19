use crate::git_failure::git_failure;
use ccvcslib::{GitVcs, VcsError};

pub(crate) fn vcs_read<T>(
    what: &str,
    read: impl FnOnce(&GitVcs) -> Result<T, VcsError>,
    fault: impl FnOnce(VcsError) -> String,
) -> Result<T, String> {
    if cjin_runner::stop_requested() {
        return Err(cjin_runner::told_to_stop(what));
    }
    read(&GitVcs::default()).map_err(|e| match &e {
        VcsError::Failed(failure) if failure.signal.is_some() && failure.exit_status.is_none() => {
            git_failure(what, true, cjin_runner::stop_requested(), fault(e))
        }
        _ => fault(e),
    })
}
