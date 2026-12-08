use super::RunLock;

/// A lock taken by `acquire_lock`, and whether another caller held it first: a caller that waited may be answered by
/// that run.
#[derive(Debug)]
pub struct LockHeld {
    pub lock: RunLock,
    pub waited: bool,
}
