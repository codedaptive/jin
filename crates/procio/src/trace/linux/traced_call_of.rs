use crate::trace::linux::arch::Arch;
use crate::trace::linux::syscall_regs::SyscallRegs;
use crate::trace::linux::traced_call::{RenameEffect, TracedCall};

const AT_FDCWD: i32 = -100;

pub(crate) fn traced_call_of(arch: Arch, regs: &SyscallRegs) -> Option<TracedCall> {
    let [first, second, ..] = regs.args;
    let path = || TracedCall::Path { dirfd: None, addr: first };
    let at = || TracedCall::Path { dirfd: dirfd(first), addr: second };
    let listing = || TracedCall::Listing { fd: low_int(first) };
    match arch {
        #[cfg(any(target_arch = "x86_64", test))]
        Arch::X86_64 => match regs.nr {
            2 | 4 | 6 | 21 | 59 | 83 | 85 => Some(path()),
            217 => Some(listing()),
            257 | 258 | 262 | 269 | 322 | 332 | 437 | 439 => Some(at()),
            _ => change_call(arch, regs),
        },
        #[cfg(any(target_arch = "aarch64", test))]
        Arch::Aarch64 => match regs.nr {
            221 => Some(path()),
            61 => Some(listing()),
            34 | 48 | 56 | 79 | 281 | 291 | 437 | 439 => Some(at()),
            _ => change_call(arch, regs),
        },
    }
}

fn change_call(arch: Arch, regs: &SyscallRegs) -> Option<TracedCall> {
    let [first, second, third, fourth, flags, _] = regs.args;
    let remove_at = || TracedCall::Remove { dirfd: dirfd(first), addr: second };
    let rename_at = |effect| TracedCall::Rename {
        from_dirfd: dirfd(first),
        from_addr: second,
        to_dirfd: dirfd(third),
        to_addr: fourth,
        effect,
    };
    match arch {
        #[cfg(any(target_arch = "x86_64", test))]
        Arch::X86_64 => match regs.nr {
            84 | 87 => Some(TracedCall::Remove { dirfd: None, addr: first }),
            263 => Some(remove_at()),
            82 => Some(TracedCall::Rename {
                from_dirfd: None,
                from_addr: first,
                to_dirfd: None,
                to_addr: second,
                effect: RenameEffect::Ordinary,
            }),
            264 => Some(rename_at(RenameEffect::Ordinary)),
            316 => Some(rename_at(rename_effect(flags))),
            _ => None,
        },
        #[cfg(any(target_arch = "aarch64", test))]
        Arch::Aarch64 => match regs.nr {
            35 => Some(remove_at()),
            38 => Some(rename_at(RenameEffect::Ordinary)),
            276 => Some(rename_at(rename_effect(flags))),
            _ => None,
        },
    }
}

fn rename_effect(flags: u64) -> RenameEffect {
    const RENAME_EXCHANGE: u64 = 2;
    const RENAME_WHITEOUT: u64 = 4;
    match flags & (RENAME_EXCHANGE | RENAME_WHITEOUT) {
        RENAME_EXCHANGE => RenameEffect::Exchange,
        RENAME_WHITEOUT => RenameEffect::Whiteout,
        _ => RenameEffect::Ordinary,
    }
}

fn dirfd(register: u64) -> Option<i32> {
    Some(low_int(register)).filter(|&fd| fd != AT_FDCWD)
}

fn low_int(register: u64) -> i32 {
    register as u32 as i32
}
