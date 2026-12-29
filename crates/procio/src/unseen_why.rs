#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnseenWhy {
    Protected,
    TraceForbidden,
    NotInjected,
    TracerCannotStart(Option<String>),
    Compat32,
    ReadLost,
    UnknownBase,
}
