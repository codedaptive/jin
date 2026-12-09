//! `BROKEN_PHRASES`: go's phrases that mean a run broke.
//!
//! No sibling unit tests: a constant table holds no logic. `go_verdict_tests.rs` proves a run holding one is
//! `broken`, but for a module `module_absent` reads as the code's fault.

/// go's phrases that mean a run said nothing about the code, matched by `find_broken` ignoring case.
pub(crate) const BROKEN_PHRASES: &[&str] = &[
    // The disk filled: the build or a test could not write.
    "No space left on device",
    // go.sum lacks a dependency's hash, so go would not build with it.
    "missing go.sum entry",
    // A module had to be fetched but GOPROXY=off forbids it.
    "module lookup disabled by GOPROXY",
    // go found no module for an imported package; `module_absent` says when that is the code's own fault.
    "cannot find module providing package",
    // go.mod must change before go builds, which `-mod=readonly` forbids.
    "go: updates to go.mod needed",
    // The network failed while resolving a module's host.
    "dial tcp: lookup",
    // The network failed while talking to the module proxy.
    "TLS handshake timeout",
    // The toolchain go.mod asks for is neither installed nor allowed to download.
    "toolchain not available",
];
