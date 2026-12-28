use super::{left_out_member::left_out_member, lock_stale::lock_stale, unlisted_member::unlisted_member};
use std::path::Path;

pub(super) fn workspace_fault(top: &Path, tracked: bool, error: &str, seen: std::time::Instant) -> Option<cjin_runner::StepFault> {
    left_out_member(error, top, Path::is_file, seen)
        .or_else(|| lock_stale(tracked, error, seen))
        .map(cjin_runner::StepFault::Tool)
        .or_else(|| unlisted_member(error).map(Into::into))
}
