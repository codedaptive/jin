//! ExitStatus: the fixed exit codes of `tn` (spec s9).

/// What an answer exits with. The code is `status as u8`; the values are fixed, so callers can rely on them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExitStatus {
    /// Every selected check is proven; for `tn checks`, every check file is sound.
    Proven = 0,
    /// At least one check failed.
    Failed = 1,
    /// A usage error, a problem in a check file, in validation/tensile.pub or in a receipt file (`tn checks` names a
    /// signed check's receipt that has no trusted signature), no check matches, not a git repository, a commit that does not
    /// resolve.
    Usage = 2,
    /// A check's runner or tool, or git, is not available.
    NotAvailable = 3,
    /// A check ran no test.
    NoTests = 4,
    /// A run hung or broke, a check is disputed, or git failed.
    Broke = 5,
    /// A check is unproven, a commit has no check file, or a partial (`--failed`) run passed, which does not prove
    /// the check.
    Unproven = 6,
}
