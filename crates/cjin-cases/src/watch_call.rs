#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchCall {
    Prove,
    Run,
    NoRun,
}
