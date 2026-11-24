//! One reading of a running child process (`read_child_activity`): what tells a slow child from a stuck one.

/// What a child process was doing when it was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ChildActivity {
    /// User plus system CPU time used so far, in the platform's own unit: only a later reading of the same
    /// process is compared against it, so the unit never matters.
    pub cpu: u64,
    /// A thread of it is running or ready to run. A child the machine is too busy to schedule is ready; a child
    /// waiting on something (a lock, a slow filesystem) is not.
    pub runnable: bool,
}
