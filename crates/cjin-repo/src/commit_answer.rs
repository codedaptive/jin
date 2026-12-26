#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommitAnswer {
    Commit(String),
    NoCommit,
    Fault(procio::RunFault),
}
