#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnseenWhy {
    Protected,
    TraceForbidden,
    NotInjected,
    TracerCannotStart,
    Compat32,
    ReadLost,
    OriginUnknown,
}
