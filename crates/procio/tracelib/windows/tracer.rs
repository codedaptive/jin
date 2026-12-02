//! `Tracer`: what the library keeps for the life of the process once DllMain has started it, and its one instance.
//! No unit tests: the library runs only inside a Windows process; proved by the Windows ZIT
//! crates/procio/tests/trace_windows.rs.

use crate::patch::Patch;
use std::sync::OnceLock;

/// `module` is this library's own (never patched); `library` its NUL-terminated full path, which `inject` loads
/// into each child; `tls` the per-thread guard's slot (`traced`); `patches` the imports to replace.
pub struct Tracer {
    pub module: usize,
    pub library: Vec<u16>,
    pub tls: u32,
    pub patches: Vec<Patch>,
}

/// Set once, in DllMain, before any import is patched, so every hook finds it.
pub static TRACER: OnceLock<Tracer> = OnceLock::new();
