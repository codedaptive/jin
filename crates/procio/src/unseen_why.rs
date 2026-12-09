//! `UnseenWhy`: why the tracer could not watch a program.

/// Why a program's reads were not seen (spec s8, "A learning run").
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
    /// Linux: a 32-bit program (x86_64 compat mode, AArch32 on aarch64, or an `int 0x80` call from 64-bit code where
    /// the kernel reports it), whose calls the 64-bit syscall table cannot decode. The fix: run it as a 64-bit
    /// program or declare its reads.
    Compat32,
    /// Linux: a call whose registers, path or folder could not be read while the program was alive, so what it read
    /// is not known. The fix: rerun; if it repeats, declare its reads.
    ReadLost,
}
