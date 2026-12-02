//! `get_regs`: the syscall number and arguments of a tracee stopped at a syscall, read with ptrace.
//!
//! No sibling unit tests: it calls ptrace on a live tracee, which a unit test may not. Its decoders (`x86_64_regs`,
//! `aarch64_regs`) have their own; it is proved by `tests/trace_linux.rs` on Linux.
//!
//! `unsafe`: the ptrace call writes the registers into the buffer it is given; the buffer is a local array of the
//! exact size of the kernel's register struct, so the kernel never writes past it.

use std::ffi::c_void;
#[cfg(target_arch = "x86_64")]
use std::ptr::null_mut;

use crate::trace::linux::arch::Arch;
use crate::trace::linux::syscall_regs::SyscallRegs;
use crate::trace::linux::sys::ptrace;

/// The architecture this build traces: the host's, since a tracee runs on the same processor as its tracer.
#[cfg(target_arch = "x86_64")]
pub(crate) const HOST: Arch = Arch::X86_64;
#[cfg(target_arch = "aarch64")]
pub(crate) const HOST: Arch = Arch::Aarch64;

/// The registers of `pid`, stopped at a syscall; `None` when ptrace refuses (it was killed meanwhile).
#[cfg(target_arch = "x86_64")]
pub(crate) fn get_regs(pid: i32) -> Option<SyscallRegs> {
    use crate::trace::linux::sys::PTRACE_GETREGS;
    use crate::trace::linux::x86_64_regs::x86_64_regs;

    // `struct user_regs_struct`: 27 eight-byte registers.
    let mut words = [0u64; 27];
    let done = unsafe { ptrace(PTRACE_GETREGS, pid, null_mut::<c_void>(), words.as_mut_ptr().cast::<c_void>()) };
    (done != -1).then(|| x86_64_regs(&words))
}

/// The registers of `pid`, stopped at a syscall; `None` when ptrace refuses (it was killed meanwhile).
#[cfg(target_arch = "aarch64")]
pub(crate) fn get_regs(pid: i32) -> Option<SyscallRegs> {
    use crate::trace::linux::aarch64_regs::aarch64_regs;
    use crate::trace::linux::sys::{NT_PRSTATUS, PTRACE_GETREGSET};

    /// `struct iovec`: where the kernel writes the register set, and how many bytes it may write.
    // Only the kernel reads the fields, so Rust's dead-code analysis sees them as never read.
    #[allow(dead_code)]
    #[repr(C)]
    struct IoVec {
        base: *mut c_void,
        len: usize,
    }

    // `struct user_pt_regs`: x0..x30, sp, pc, pstate, 34 eight-byte words.
    let mut words = [0u64; 34];
    let mut iov = IoVec { base: words.as_mut_ptr().cast::<c_void>(), len: std::mem::size_of_val(&words) };
    let set = NT_PRSTATUS as usize as *mut c_void;
    let done = unsafe { ptrace(PTRACE_GETREGSET, pid, set, (&mut iov as *mut IoVec).cast::<c_void>()) };
    (done != -1).then(|| aarch64_regs(&words))
}
