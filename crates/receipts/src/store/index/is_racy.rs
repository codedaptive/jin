use super::FileStamp;

/// Whether a directory file with `stamp` may have been edited after the index built at `built_at_ns` read it without
/// its stamp showing it (git's racy rule): its modification or change time is at or after the build time, so an edit
/// in that same clock tick would leave the stamp as the index kept it. Any stamp is racy when the build time is
/// unknown.
pub(super) fn is_racy(stamp: &FileStamp, built_at_ns: Option<i128>) -> bool {
    built_at_ns.is_none_or(|built_at| stamp.mtime_ns >= built_at || stamp.ctime_ns >= built_at)
}
