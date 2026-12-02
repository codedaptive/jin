//! `SyscallRegs`: the syscall number and the six arguments of a tracee stopped at a syscall, whatever the
//! architecture.
//!
//! No sibling unit tests: plain data. The decoders that fill it (`x86_64_regs`, `aarch64_regs`) have their own.

/// The syscall a tracee is entering: its number and its six argument registers, in the kernel's argument order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SyscallRegs {
    /// The syscall's number in the architecture's table.
    pub(crate) nr: u64,
    /// The arguments, first to sixth.
    pub(crate) args: [u64; 6],
}
