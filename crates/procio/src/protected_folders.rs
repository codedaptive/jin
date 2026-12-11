//! `PROTECTED_FOLDERS`: the folders whose programs macOS keeps the tracer library out of.

/// The folders spec s8 names that macOS protects (System Integrity Protection, SIP). The system drops
/// `DYLD_INSERT_LIBRARIES` for programs under them, so on macOS the tracer cannot watch a program under them.
pub const PROTECTED_FOLDERS: [&str; 4] = ["/usr/bin", "/bin", "/sbin", "/System"];
