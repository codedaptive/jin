//! `TracedStart`: a traced run's program, started, and whether it can be traced.
//!
//! No sibling unit tests: plain data. It is proved with `spawn_traced` by `tests/trace_linux.rs` on Linux.

use std::process::Child;

/// The program `spawn_traced` started.
pub(crate) enum TracedStart {
    /// It asked to be traced and is stopped just after its exec, waiting for the tracer to set its options.
    Traced(Child),
    /// The system refused to let it be traced (Yama's `ptrace_scope`, seccomp, a container, or a tracer it already
    /// has): it runs untraced.
    Forbidden(Child),
}
