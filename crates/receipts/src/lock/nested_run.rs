use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NestedRun {
    pub(crate) holder: u32,
}

impl fmt::Display for NestedRun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "started inside the ccjin run with pid {} in the same folder: run the inner command directly or in another checkout", self.holder)
    }
}

impl std::error::Error for NestedRun {}
