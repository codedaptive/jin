//! `UnseenWhy`: why the tracer could not watch a program.

/// Why a program's reads were not seen (spec s8, "A learning run").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnseenWhy {
    /// macOS: a program the system protects (SIP: under `/usr/bin`, `/bin`, `/sbin` or `/System`, or a hardened
    /// binary), which drops `DYLD_*` and so the tracer library, for itself and everything it starts.
    Protected,
    /// Linux: `ptrace` was refused (yama's ptrace_scope, seccomp, a container).
    TraceForbidden,
    /// The library could not load, or a spawned child ended without ever announcing its start.
    NotInjected,
    /// The tracer itself could not start on this machine.
    TracerCannotStart,
    /// Linux: a 32-bit program (x86_64 compat mode, AArch32 on aarch64, or an `int 0x80` call from 64-bit code where
    /// the kernel reports it), whose calls the 64-bit syscall table cannot decode. The fix: run it as a 64-bit
    /// program or declare its reads.
    Compat32,
    /// macOS lost a report record, or Linux could not read a call's registers, path or folder
    /// while the program was alive. The program's reads are incomplete.
    ReadLost,
}
