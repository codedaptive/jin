//! `Arch`: the processor architectures the Linux tracer reads syscalls for.
//!
//! No sibling unit tests: plain data. Its use is tested through `traced_call_of`.

/// Which kernel syscall table and register layout a stopped tracee's registers follow. A build names only its
/// own architecture (and both in a test build), so neither variant is ever dead code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arch {
    /// x86_64: the numbers of `arch/x86/entry/syscalls/syscall_64.tbl`.
    #[cfg(any(target_arch = "x86_64", test))]
    X86_64,
    /// aarch64: the generic numbers of `include/uapi/asm-generic/unistd.h`.
    #[cfg(any(target_arch = "aarch64", test))]
    Aarch64,
}
