use super::LockHeld;

/// The run locks `take_run_locks` took, held only to be dropped: the check's lock, and the folder's unless the check
/// is parallel. Fields drop in declaration order, so the check's lock is let go before the folder's, the reverse of
/// taking them. `waited` is true when another caller held either lock first.
#[derive(Debug)]
pub(crate) struct RunLocks {
    pub(crate) _check: LockHeld,
    pub(crate) _folder: Option<LockHeld>,
    pub(crate) waited: bool,
}
