//! `aarch64_compat32`: whether an aarch64 tracee stopped at a syscall entry is making an AArch32 call.

/// `AUDIT_ARCH_AARCH64`, the arch `PTRACE_GET_SYSCALL_INFO` reports for a 64-bit call. An AArch32 call reports
/// `AUDIT_ARCH_ARM` (0x4000_0028).
const AUDIT_ARCH_AARCH64: u32 = 0xC000_00B7;

/// The byte length of `struct user_pt_regs` (34 eight-byte words), what `PTRACE_GETREGSET` `NT_PRSTATUS` fills for
/// a 64-bit tracee. An AArch32 tracee gets the 72-byte compat set (18 four-byte registers) instead.
const USER_PT_REGS_LEN: usize = 272;

/// True when the call is an AArch32 one, whose number and arguments the 64-bit table cannot decode.
///
/// `info` is the first eight bytes of the kernel's `struct ptrace_syscall_info` as `PTRACE_GET_SYSCALL_INFO` wrote
/// them, little-endian: op (u8), three pad bytes, then `arch` (u32) at byte offset 4, the word's high half. With it,
/// the call is AArch32 when `arch` is not `AUDIT_ARCH_AARCH64`. `info` is None when the kernel lacks the request
/// (before Linux 5.3); then the answer is whether `written`, the byte length `PTRACE_GETREGSET` left in the iovec,
/// is anything but the 64-bit register set's.
pub(crate) fn aarch64_compat32(info: Option<u64>, written: usize) -> bool {
    match info {
        Some(word) => (word >> 32) as u32 != AUDIT_ARCH_AARCH64,
        None => written != USER_PT_REGS_LEN,
    }
}
