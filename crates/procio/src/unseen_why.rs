#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnseenWhy {
    Protected,
    CopyFailed(String),
    TraceForbidden,
    NotInjected,
    TracerCannotStart,
    Compat32,
    ReadLost,
}
