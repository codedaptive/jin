use super::{left_out_member::left_out_member, lock_stale::lock_stale};
use std::path::Path;

pub(super) fn workspace_fault(top: &Path, tracked: bool, error: &str) -> Option<String> {
    left_out_member(error, top, Path::is_file).or_else(|| lock_stale(tracked, error))
}
