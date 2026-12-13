//! jintrace: the learning tracer's library on macOS (spec s8 "A learning run"). procio names it in
//! `DYLD_INSERT_LIBRARIES` with `JIN_TRACE_DIR` set to a folder; dyld then sends every call this library interposes
//! here first, from every image but this one. Each call that reads, lists or asks about a path appends a record to
//! `<JIN_TRACE_DIR>/<pid>` and returns the real call's result unchanged; each exec and spawn passes the library on to
//! the program started. With `JIN_TRACE_DIR` unset at load it records nothing and passes every call through.
//!
//! The record format, which procio's parser reads: one kind byte, then a fixed number of fields, each ended by a NUL
//! byte. `S` start (parent pid, own executable path); `R` read (base, path); `X` exec (pid that runs the program,
//! program path, base); `F` the exec just recorded failed (no fields). The base is empty for an absolute path, else
//! the folder a relative path was resolved against.
//!
//! Built by procio's `build.rs` with plain rustc: std only, no crates, `panic=abort`, so no code here may panic.

mod config;
mod executable_path;
mod hook_access;
mod hook_exec;
mod hook_getattrlist;
mod hook_open;
mod hook_posix_spawn;
mod hook_stat;
mod init;
mod path_base;
mod quietly;
mod record_bytes;
mod record_exec;
mod record_read;
mod report_fd;
mod substitute;
mod sys;
#[path = "../../src/trace/macos/trace_env.rs"]
mod trace_env;
mod traced_envp;
mod write_record;

/// One entry of dyld's interpose table: calls to `original` from other images go to `replacement`.
#[repr(C)]
struct Interpose {
    replacement: *const (),
    original: *const (),
}

// SAFETY: the table holds code addresses only; dyld reads it at load and nothing writes it, so sharing it between
// threads is sound.
unsafe impl Sync for Interpose {}

/// dyld reads `__DATA,__interpose` of an inserted image and binds every other image's calls to each `original`
/// to its `replacement`. The names bound on arm64 are the plain ones (`_stat`, not `_stat$INODE64`); the hook
/// files pick the x86_64 names.
#[used]
#[link_section = "__DATA,__interpose"]
static INTERPOSE: [Interpose; 11] = [
    Interpose { replacement: hook_open::hook_open as *const (), original: hook_open::open as *const () },
    Interpose { replacement: hook_open::hook_openat as *const (), original: hook_open::openat as *const () },
    Interpose { replacement: hook_open::hook_opendir as *const (), original: hook_open::opendir as *const () },
    Interpose { replacement: hook_stat::hook_stat as *const (), original: hook_stat::stat as *const () },
    Interpose { replacement: hook_stat::hook_lstat as *const (), original: hook_stat::lstat as *const () },
    Interpose { replacement: hook_stat::hook_fstatat as *const (), original: hook_stat::fstatat as *const () },
    Interpose { replacement: hook_access::hook_access as *const (), original: hook_access::access as *const () },
    Interpose { replacement: hook_access::hook_faccessat as *const (), original: hook_access::faccessat as *const () },
    Interpose {
        replacement: hook_getattrlist::hook_getattrlist as *const (),
        original: hook_getattrlist::getattrlist as *const (),
    },
    Interpose { replacement: hook_exec::hook_execve as *const (), original: hook_exec::execve as *const () },
    Interpose {
        replacement: hook_posix_spawn::hook_posix_spawn as *const (),
        original: hook_posix_spawn::posix_spawn as *const (),
    },
];
