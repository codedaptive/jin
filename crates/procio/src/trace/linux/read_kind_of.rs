//! Decode open flags at entry while the tracee's arguments are available.
use super::{arch::Arch, syscall_regs::SyscallRegs};
use crate::{ReadKind, UnseenWhy};
use std::os::unix::fs::FileExt;

/// A write or exclusive creation still needs a successful return at the exit stop.
pub(super) fn read_kind_of(pid: i32, arch: Arch, regs: &SyscallRegs) -> Result<ReadKind, UnseenWhy> {
    let [_, second, third, ..] = regs.args;
    let flags = if regs.nr == 437 {
        // openat2 takes a pointer to open_how, whose first field is a u64.
        let mut bytes = [0; 8];
        std::fs::File::open(format!("/proc/{pid}/mem"))
            .and_then(|f| f.read_exact_at(&mut bytes, third)).map_err(|_| UnseenWhy::ReadLost)?;
        u64::from_ne_bytes(bytes)
    } else {
        third
    };
    Ok(match arch {
        #[cfg(any(target_arch = "x86_64", test))]
        Arch::X86_64 => match regs.nr {
            4 | 6 | 21 | 262 | 269 | 332 | 439 => ReadKind::Probe,
            217 => ReadKind::List,
            2 => open(second, 0o200000),
            83 | 258 => ReadKind::Create, // mkdir, mkdirat
            85 => ReadKind::Write, // creat
            257 | 437 => open(flags, 0o200000),
            _ => ReadKind::Open,
        },
        #[cfg(any(target_arch = "aarch64", test))]
        Arch::Aarch64 => match regs.nr {
            48 | 79 | 291 | 439 => ReadKind::Probe,
            34 => ReadKind::Create, // mkdirat
            61 => ReadKind::List,
            56 | 437 => open(flags, 0o40000),
            _ => ReadKind::Open,
        },
    })
}

fn open(flags: u64, directory: u64) -> ReadKind {
    const CREATE_EXCLUSIVE: u64 = 0o100 | 0o200;
    if flags & directory != 0 {
        ReadKind::List
    } else if flags & CREATE_EXCLUSIVE == CREATE_EXCLUSIVE {
        ReadKind::Create
    } else if flags & (3 | 0o1000) != 0 {
        ReadKind::Write
    } else {
        ReadKind::Open
    }
}
