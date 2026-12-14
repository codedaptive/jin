//! `get_regs`: the syscall number and arguments of a tracee stopped at a syscall, read with ptrace.
//!
//! A 32-bit call is told apart from a 64-bit one before it is decoded. The arch `PTRACE_GET_SYSCALL_INFO` reports
//! (Linux 5.3 and later) takes precedence; without it, x86_64 reads cs (word 17 of `struct user_regs_struct`, 0x23
//! for a 32-bit process) and aarch64 the length `PTRACE_GETREGSET` writes (the 72-byte compat set for AArch32).
//! The limit: before 5.3, an `int 0x80` call from 64-bit code keeps cs 0x33 and is decoded with the 64-bit table.
//!
//! No sibling unit tests: it calls ptrace on a live tracee, which a unit test may not. Its decoders (`x86_64_regs`,
//! `aarch64_regs`, `x86_64_compat32`, `aarch64_compat32`, `read_lost`) have their own; it is proved by
//! `tests/trace_linux.rs` on Linux.
//!
//! `unsafe`: each ptrace call writes into the buffer it is given, a local of at least the size it is told it may
//! write: eight bytes of the syscall info, and an array of the exact size of the kernel's register struct.

use std::ffi::c_void;
use std::io;
#[cfg(target_arch = "x86_64")]
use std::ptr::null_mut;

use crate::trace::linux::arch::Arch;
use crate::trace::linux::read_lost::read_lost;
use crate::trace::linux::syscall_regs::SyscallRegs;
use crate::trace::linux::sys::{ptrace, PTRACE_GET_SYSCALL_INFO};
use crate::unseen_why::UnseenWhy;

/// The architecture this build traces: the host's, since a tracee runs on the same processor as its tracer.
#[cfg(target_arch = "x86_64")]
pub(crate) const HOST: Arch = Arch::X86_64;
#[cfg(target_arch = "aarch64")]
pub(crate) const HOST: Arch = Arch::Aarch64;

/// The registers of `pid`, stopped at a syscall entry. `Ok(None)` when the tracee is gone (killed meanwhile, so the
/// call never runs); `Err(ReadLost)` when the registers could not be read while it was alive; `Err(Compat32)` when
/// the call is a 32-bit one (`x86_64_compat32`, from the syscall info or cs), which the 64-bit table cannot decode.
#[cfg(target_arch = "x86_64")]
pub(crate) fn get_regs(pid: i32) -> Result<Option<(SyscallRegs, i64)>, UnseenWhy> {
    use crate::trace::linux::sys::PTRACE_GETREGS;
    use crate::trace::linux::x86_64_compat32::x86_64_compat32;
    use crate::trace::linux::x86_64_regs::x86_64_regs;

    let info = syscall_info(pid);
    // `struct user_regs_struct`: 27 eight-byte registers.
    let mut words = [0u64; 27];
    let done = unsafe { ptrace(PTRACE_GETREGS, pid, null_mut::<c_void>(), words.as_mut_ptr().cast::<c_void>()) };
    if done == -1 {
        return failed();
    }
    if x86_64_compat32(info, &words) {
        return Err(UnseenWhy::Compat32);
    }
    Ok(Some((x86_64_regs(&words), words[10] as i64)))
}

/// The registers of `pid`, stopped at a syscall entry. `Ok(None)` when the tracee is gone (killed meanwhile, so the
/// call never runs); `Err(ReadLost)` when the registers could not be read while it was alive; `Err(Compat32)` when
/// the call is an AArch32 one (`aarch64_compat32`, from the syscall info or the length of the register set the
/// kernel wrote), which the 64-bit table cannot decode.
#[cfg(target_arch = "aarch64")]
pub(crate) fn get_regs(pid: i32) -> Result<Option<(SyscallRegs, i64)>, UnseenWhy> {
    use crate::trace::linux::aarch64_compat32::aarch64_compat32;
    use crate::trace::linux::aarch64_regs::aarch64_regs;
    use crate::trace::linux::sys::{NT_PRSTATUS, PTRACE_GETREGSET};

    /// `struct iovec`: where the kernel writes the register set, and how many bytes it may write; the kernel sets
    /// `len` to the bytes it wrote.
    // Only the kernel reads `base`, so Rust's dead-code analysis sees it as never read.
    #[allow(dead_code)]
    #[repr(C)]
    struct IoVec {
        base: *mut c_void,
        len: usize,
    }

    let info = syscall_info(pid);
    // `struct user_pt_regs`: x0..x30, sp, pc, pstate, 34 eight-byte words.
    let mut words = [0u64; 34];
    let mut iov = IoVec { base: words.as_mut_ptr().cast::<c_void>(), len: std::mem::size_of_val(&words) };
    let set = NT_PRSTATUS as usize as *mut c_void;
    let done = unsafe { ptrace(PTRACE_GETREGSET, pid, set, (&mut iov as *mut IoVec).cast::<c_void>()) };
    if done == -1 {
        return failed();
    }
    if aarch64_compat32(info, iov.len) {
        return Err(UnseenWhy::Compat32);
    }
    Ok(Some((aarch64_regs(&words), words[0] as i64)))
}

/// The first eight bytes of `pid`'s `struct ptrace_syscall_info` (op and arch), or `None` when the kernel lacks
/// `PTRACE_GET_SYSCALL_INFO` (before Linux 5.3) or the request failed. The call returns the size the kernel would
/// write, -1 on failure.
fn syscall_info(pid: i32) -> Option<u64> {
    let mut word = 0u64;
    let data = (&mut word as *mut u64).cast::<c_void>();
    let size = unsafe { ptrace(PTRACE_GET_SYSCALL_INFO, pid, 8usize as *mut c_void, data) };
    (size > 0).then_some(word)
}

/// The outcome of a register read that failed, from the error it left: `Ok(None)` when the tracee is gone,
/// `Err(ReadLost)` otherwise (`read_lost`).
fn failed() -> Result<Option<(SyscallRegs, i64)>, UnseenWhy> {
    if read_lost(&io::Error::last_os_error()) {
        Err(UnseenWhy::ReadLost)
    } else {
        Ok(None)
    }
}
