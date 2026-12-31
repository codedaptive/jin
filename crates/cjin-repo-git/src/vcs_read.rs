use ccvcslib::{GitVcs, VcsError};

pub(crate) fn vcs_read<T>(
    what: &str,
    read: impl FnOnce(&GitVcs) -> Result<T, VcsError>,
    fault: impl FnOnce(VcsError) -> String,
) -> Result<T, String> {
    if cjin_runner::stop_requested() {
        return Err(cjin_runner::told_to_stop(what));
    }
    let answer = read(&GitVcs::default());
    if cjin_runner::stop_requested() {
        return Err(cjin_runner::told_to_stop(what));
    }
    answer.map_err(fault)
}
