//! trace: the learning tracer's platform parts (spec s8 "A learning run").

// Unix test builds keep the pure parts so their unit tests run on every unix host; parsing a report turns its
// bytes into paths with `OsStrExt`, which is unix only.
#[cfg(any(target_os = "macos", all(test, unix)))]
pub(crate) mod macos;
// Linux's ptrace tracer; test builds keep its pure decoders, which are portable, so their unit tests run on every
// host.
#[cfg(any(target_os = "linux", test))]
pub(crate) mod linux;
// The run the tracer cannot watch: every platform but Linux on the architectures whose syscalls its tracer reads.
#[cfg(all(
    any(unix, windows),
    not(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))
))]
pub(crate) mod untraced;
// Test builds keep the Windows pure parts (report parsing, path resolution, the could-not-see mapping) so their
// unit tests run on every host; the parts that call Windows are cfg(windows) inside.
#[cfg(any(windows, test))]
pub(crate) mod windows;
