use super::LockHeld;

#[derive(Debug)]
pub(crate) struct RunLocks {
    pub(crate) _check: LockHeld,
    pub(crate) _folder: Option<LockHeld>,
    pub(crate) waited: bool,
    pub(crate) held_since_ms: Option<u64>,
}
