use super::HeldRunLock;

#[derive(Debug)]
pub(crate) struct RunLocks {
    pub(crate) _check: HeldRunLock,
    pub(crate) _folder: Option<HeldRunLock>,
    pub(crate) waited: bool,
    pub(crate) held_since_ms: Option<u64>,
}
