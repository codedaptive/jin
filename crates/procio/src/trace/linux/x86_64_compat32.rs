//! `x86_64_compat32`: whether an x86_64 tracee stopped at a syscall entry is making a 32-bit call.

/// `AUDIT_ARCH_X86_64`, the arch `PTRACE_GET_SYSCALL_INFO` reports for a call through the 64-bit table. A 32-bit
/// call reports `AUDIT_ARCH_I386` (0x4000_0003).
const AUDIT_ARCH_X86_64: u32 = 0xC000_003E;

/// The 32-bit user code segment; 64-bit code runs with 0x33.
const USER32_CS: u64 = 0x23;

/// True when the call is a 32-bit one, whose number and arguments the 64-bit table cannot decode.
///
/// `info` is the first eight bytes of the kernel's `struct ptrace_syscall_info` as `PTRACE_GET_SYSCALL_INFO` wrote
/// them, little-endian: op (u8), three pad bytes, then `arch` (u32) at byte offset 4, the word's high half. With it,
/// the call is 32-bit when `arch` is not `AUDIT_ARCH_X86_64`; that catches `int 0x80` from 64-bit code too, which
/// the kernel marks TS_COMPAT while cs stays 0x33.
///
/// `info` is None when the kernel lacks the request (before Linux 5.3). Then the answer comes from cs, word 17 of
/// `words` (`struct user_regs_struct`: r15 r14 r13 r12 rbp rbx r11 r10 r9 r8 rax rcx rdx rsi rdi orig_rax rip cs
/// ...): 0x23 means a 32-bit process. The limit: an `int 0x80` from 64-bit code is not seen this way.
pub(crate) fn x86_64_compat32(info: Option<u64>, words: &[u64; 27]) -> bool {
    match info {
        Some(word) => (word >> 32) as u32 != AUDIT_ARCH_X86_64,
        None => words[17] == USER32_CS,
    }
}
