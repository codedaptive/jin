//! `traced_call_of`: which recorded syscall a tracee is entering, from its number and arguments.

use crate::trace::linux::arch::Arch;
use crate::trace::linux::syscall_regs::SyscallRegs;
use crate::trace::linux::traced_call::TracedCall;

/// The `dirfd` value that means "the working folder" (`AT_FDCWD` in `include/uapi/linux/fcntl.h`).
const AT_FDCWD: i32 = -100;

/// The call `regs` makes on `arch`, when it is one the tracer records: a path it opens, reads, runs or asks about
/// (open, stat, lstat, access, execve and the `*at` forms: openat, openat2, newfstatat, statx, faccessat,
/// faccessat2, execveat), or a folder it lists (getdents64). Any other call is `None`. The numbers are the
/// kernel's per-architecture tables; aarch64 has the `*at` forms only (and execve).
pub(crate) fn traced_call_of(arch: Arch, regs: &SyscallRegs) -> Option<TracedCall> {
    let [first, second, ..] = regs.args;
    let path = || TracedCall::Path { dirfd: None, addr: first };
    let at = || TracedCall::Path { dirfd: dirfd(first), addr: second };
    let listing = || TracedCall::Listing { fd: low_int(first) };
    match arch {
        #[cfg(any(target_arch = "x86_64", test))]
        Arch::X86_64 => match regs.nr {
            // open, stat, lstat, access, execve, mkdir, creat
            2 | 4 | 6 | 21 | 59 | 83 | 85 => Some(path()),
            // getdents64
            217 => Some(listing()),
            // openat, mkdirat, newfstatat, faccessat, execveat, statx, openat2, faccessat2
            257 | 258 | 262 | 269 | 322 | 332 | 437 | 439 => Some(at()),
            _ => None,
        },
        #[cfg(any(target_arch = "aarch64", test))]
        Arch::Aarch64 => match regs.nr {
            // execve
            221 => Some(path()),
            // getdents64
            61 => Some(listing()),
            // mkdirat, faccessat, openat, newfstatat, execveat, statx, openat2, faccessat2
            34 | 48 | 56 | 79 | 281 | 291 | 437 | 439 => Some(at()),
            _ => None,
        },
    }
}

/// A `dirfd` argument: `None` for `AT_FDCWD`, else the descriptor.
fn dirfd(register: u64) -> Option<i32> {
    Some(low_int(register)).filter(|&fd| fd != AT_FDCWD)
}

/// An `int` argument: the kernel reads only the register's low 32 bits for one, and the upper half may hold
/// anything (a sign extension, or what was there before), so the truncation is the value.
fn low_int(register: u64) -> i32 {
    register as u32 as i32
}
