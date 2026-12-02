use crate::trace::linux::arch::Arch;
use crate::trace::linux::syscall_regs::SyscallRegs;
use crate::trace::linux::traced_call::TracedCall;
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
