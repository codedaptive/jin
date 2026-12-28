//! `UnseenWhy`: why the tracer could not watch a program.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnseenWhy {
    Protected,
    TraceForbidden,
    NotInjected,
    TracerCannotStart(Option<String>),
    Compat32,
    ReadLost,
}
