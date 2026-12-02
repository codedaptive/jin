//! `x86_64_regs`: the syscall number and arguments from an x86_64 tracee's registers.

use crate::trace::linux::syscall_regs::SyscallRegs;

/// Reads `words`, the kernel's `struct user_regs_struct` as `PTRACE_GETREGS` fills it, in its order: r15 r14 r13
/// r12 rbp rbx r11 r10 r9 r8 rax rcx rdx rsi rdi orig_rax rip cs eflags rsp ss fs_base gs_base ds es fs gs. The
/// number is `orig_rax` (rax itself is overwritten with the return value at the syscall's exit), and the arguments
/// are rdi, rsi, rdx, r10, r8, r9, the syscall convention's order.
pub(crate) fn x86_64_regs(words: &[u64; 27]) -> SyscallRegs {
    SyscallRegs { nr: words[15], args: [words[14], words[13], words[12], words[7], words[9], words[8]] }
}
