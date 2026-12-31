use crate::trace::linux::arch::Arch;
use crate::trace::linux::syscall_regs::SyscallRegs;
use crate::trace::linux::traced_call::{RenameEffect, TracedCall};
use crate::trace::linux::traced_call_of::traced_call_of;

/// A call numbered `nr` with first argument 3 (a descriptor, or a path's address) and second 0x2000.
fn regs(nr: u64) -> SyscallRegs {
    SyscallRegs { nr, args: [3, 0x2000, 0, 0, 0, 0] }
}

const PATH: Option<TracedCall> = Some(TracedCall::Path { dirfd: None, addr: 3 });
const AT: Option<TracedCall> = Some(TracedCall::Path { dirfd: Some(3), addr: 0x2000 });
const LISTING: Option<TracedCall> = Some(TracedCall::Listing { fd: 3 });

#[test]
fn traced_call_of_reads_the_x86_64_table() {
    let cases = [
        ("open", 2, PATH),
        ("stat", 4, PATH),
        ("lstat", 6, PATH),
        ("access", 21, PATH),
        ("execve", 59, PATH),
        ("getdents64", 217, LISTING),
        ("openat", 257, AT),
        ("newfstatat", 262, AT),
        ("faccessat", 269, AT),
        ("execveat", 322, AT),
        ("statx", 332, AT),
        ("openat2", 437, AT),
        ("faccessat2", 439, AT),
        ("read, not recorded", 0, None),
        ("close, not recorded", 3, None),
        ("openat on aarch64's number, not recorded", 56, None),
    ];
    for (name, nr, expected) in cases {
        assert_eq!(traced_call_of(Arch::X86_64, &regs(nr)), expected, "{name}");
    }
}

#[test]
fn traced_call_of_reads_the_aarch64_table() {
    let cases = [
        ("faccessat", 48, AT),
        ("openat", 56, AT),
        ("getdents64", 61, LISTING),
        ("newfstatat", 79, AT),
        ("execve", 221, PATH),
        ("execveat", 281, AT),
        ("statx", 291, AT),
        ("openat2", 437, AT),
        ("faccessat2", 439, AT),
        ("read, not recorded", 63, None),
        ("open on x86_64's number, not recorded", 2, None),
        ("openat on x86_64's number, not recorded", 257, None),
    ];
    for (name, nr, expected) in cases {
        assert_eq!(traced_call_of(Arch::Aarch64, &regs(nr)), expected, "{name}");
    }
}

#[test]
fn traced_call_of_reads_remove_and_rename_calls() {
    let remove = |dirfd, addr| Some(TracedCall::Remove { dirfd, addr });
    let rename = |from_dirfd, to_dirfd| Some(TracedCall::Rename {
        from_dirfd, from_addr: 0x1000, to_dirfd, to_addr: 0x2000, effect: RenameEffect::Ordinary,
    });
    let cwd = 0xffff_ffff_ffff_ff9c;
    let cases = [
        ("x86 unlink", Arch::X86_64, 87, [0x1000, 0, 0, 0, 0, 0], remove(None, 0x1000)),
        ("x86 rmdir", Arch::X86_64, 84, [0x1000, 0, 0, 0, 0, 0], remove(None, 0x1000)),
        ("x86 unlinkat", Arch::X86_64, 263, [3, 0x1000, 0, 0, 0, 0], remove(Some(3), 0x1000)),
        ("x86 unlinkat directory", Arch::X86_64, 263, [cwd, 0x1000, 0x200, 0, 0, 0], remove(None, 0x1000)),
        ("arm unlinkat", Arch::Aarch64, 35, [3, 0x1000, 0, 0, 0, 0], remove(Some(3), 0x1000)),
        ("arm unlinkat directory", Arch::Aarch64, 35, [cwd, 0x1000, 0x200, 0, 0, 0], remove(None, 0x1000)),
        ("x86 rename ignores fifth register", Arch::X86_64, 82, [0x1000, 0x2000, 0, 0, 4, 0], rename(None, None)),
        ("x86 renameat ignores fifth register", Arch::X86_64, 264, [3, 0x1000, 4, 0x2000, 2, 0], rename(Some(3), Some(4))),
        ("arm renameat ignores fifth register", Arch::Aarch64, 38, [3, 0x1000, 4, 0x2000, 2, 0], rename(Some(3), Some(4))),
        ("x86 renameat2 no flags", Arch::X86_64, 316, [cwd, 0x1000, 4, 0x2000, 0, 0], rename(None, Some(4))),
        ("x86 renameat2 noreplace", Arch::X86_64, 316, [cwd, 0x1000, 4, 0x2000, 1, 0], rename(None, Some(4))),
        ("arm renameat2 no flags", Arch::Aarch64, 276, [3, 0x1000, cwd, 0x2000, 0, 0], rename(Some(3), None)),
        ("arm renameat2 noreplace", Arch::Aarch64, 276, [3, 0x1000, cwd, 0x2000, 1, 0], rename(Some(3), None)),
    ];
    for (name, arch, nr, args, expected) in cases {
        assert_eq!(traced_call_of(arch, &SyscallRegs { nr, args }), expected, "{name}");
    }
}

macro_rules! renameat2_flag_rows {
    ($(($name:ident, $arch:expr, $nr:expr, $flags:expr, $effect:ident)),* $(,)?) => {$(
        #[test]
        fn $name() {
            let regs = SyscallRegs { nr: $nr, args: [3, 0x1000, 4, 0x2000, $flags, 0] };
            assert_eq!(traced_call_of($arch, &regs), Some(TracedCall::Rename {
                from_dirfd: Some(3), from_addr: 0x1000, to_dirfd: Some(4), to_addr: 0x2000,
                effect: RenameEffect::$effect,
            }));
        }
    )*};
}

renameat2_flag_rows!(
    (x86_renameat2_exchange, Arch::X86_64, 316, 2, Exchange),
    (x86_renameat2_whiteout, Arch::X86_64, 316, 4, Whiteout),
    (x86_renameat2_whiteout_noreplace, Arch::X86_64, 316, 5, Whiteout),
    (arm_renameat2_exchange, Arch::Aarch64, 276, 2, Exchange),
    (arm_renameat2_whiteout, Arch::Aarch64, 276, 4, Whiteout),
    (arm_renameat2_whiteout_noreplace, Arch::Aarch64, 276, 5, Whiteout),
);

#[test]
fn traced_call_of_reads_at_fdcwd_as_the_working_folder() {
    // AT_FDCWD is -100: 0xffffff9c in the low 32 bits, whatever the upper half holds.
    let cases = [
        ("sign-extended AT_FDCWD", 0xffff_ffff_ffff_ff9c, None),
        ("AT_FDCWD in the low half only", 0x0000_0000_ffff_ff9c, None),
        ("a real descriptor", 7, Some(7)),
        ("a real descriptor with junk above", 0xdead_beef_0000_0007, Some(7)),
    ];
    for (name, first, dirfd) in cases {
        let regs = SyscallRegs { nr: 257, args: [first, 0x2000, 0, 0, 0, 0] };
        let expected = Some(TracedCall::Path { dirfd, addr: 0x2000 });
        assert_eq!(traced_call_of(Arch::X86_64, &regs), expected, "x86_64 {name}");
        let regs = SyscallRegs { nr: 56, ..regs };
        assert_eq!(traced_call_of(Arch::Aarch64, &regs), expected, "aarch64 {name}");
    }
}
