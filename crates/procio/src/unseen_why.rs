//! `UnseenWhy`: why the tracer could not watch a program.

/// Why a program's reads were not seen (spec s8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnseenWhy {
    /// macOS: a program the system protects (SIP: under `/usr/bin`, `/bin`, `/sbin` or `/System`, or a hardened
    /// binary), which drops `DYLD_*` and so the tracer library, for itself and everything it starts.
    Protected,
    /// Linux: `ptrace` was refused (yama's ptrace_scope, seccomp, a container).
    TraceForbidden,
    /// Windows: a process the tracer library could not be loaded into.
    NotInjected,
    /// The tracer itself could not start on this machine.
    TracerCannotStart,
}
