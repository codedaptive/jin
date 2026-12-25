use super::ended_runs::ended_runs;
use super::told_kept::told_kept;

pub(super) fn error_told(error: &str, lost: bool, said: &dyn Fn(usize) -> Option<String>) -> Option<String> {
    let ended = ended_runs(&[], error);
    told_kept(said(ended), ended, !lost && !crate::save_failed::save_failed(error))
}
