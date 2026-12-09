//! `aarch64_regs`: the syscall number and arguments from an aarch64 tracee's registers.

use crate::trace::linux::syscall_regs::SyscallRegs;

/// Reads `words`, the kernel's `struct user_pt_regs` as `PTRACE_GETREGSET` with `NT_PRSTATUS` fills it: x0 to x30,
/// then sp, pc and pstate. The number is x8 and the arguments are x0 to x5, the syscall convention's registers. x0
/// holds the first argument only at the syscall's entry: the return value replaces it at the exit.
pub(crate) fn aarch64_regs(words: &[u64; 34]) -> SyscallRegs {
    SyscallRegs { nr: words[8], args: [words[0], words[1], words[2], words[3], words[4], words[5]] }
}
