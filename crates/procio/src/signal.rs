//! `Signal`: the signals Tensile sends to stop a process.

/// `Term` asks the process to stop; `Kill` stops it when it has not after the grace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signal {
    Term,
    Kill,
}
