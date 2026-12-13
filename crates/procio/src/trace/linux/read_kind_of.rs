//! How a recorded syscall uses the path it names.

use crate::trace::linux::arch::Arch;
use crate::trace::linux::syscall_regs::SyscallRegs;
use crate::ReadKind;

/// `Probe` for the calls that only look at a path (stat, lstat, access, newfstatat, faccessat, statx), `List` for a
/// folder listing (getdents64) and an open with `O_DIRECTORY`, `Open` for every other recorded call (open, openat,
/// openat2, exec).
pub(crate) fn read_kind_of(arch: Arch, regs: &SyscallRegs) -> ReadKind {
    let [_, second, third, ..] = regs.args;
    match arch {
        #[cfg(any(target_arch = "x86_64", test))]
        Arch::X86_64 => match regs.nr {
            4 | 6 | 21 | 262 | 269 | 332 | 439 => ReadKind::Probe,
            217 => ReadKind::List,
            2 if second & 0o200000 != 0 => ReadKind::List,
            257 if third & 0o200000 != 0 => ReadKind::List,
            _ => ReadKind::Open,
        },
        #[cfg(any(target_arch = "aarch64", test))]
        Arch::Aarch64 => match regs.nr {
            48 | 79 | 291 | 439 => ReadKind::Probe,
            61 => ReadKind::List,
            56 if third & 0o40000 != 0 => ReadKind::List,
            _ => ReadKind::Open,
        },
    }
}
