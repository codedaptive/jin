//! jintrace: the learning tracer's library on macOS (spec s8 "A learning run"). procio names it in
//! `DYLD_INSERT_LIBRARIES`. Each process appends records to its own file in every folder
//! listed in `JIN_TRACE_DIR`. Spawn and exec carry the library and the folders to the next
//! program. Without `JIN_TRACE_DIR` the hooks pass calls through unchanged.
//!
//! Procio describes the record format in `src/trace/macos/report_record.rs`.
//!
//! Built by procio's `build.rs` with plain rustc: std only, no crates, `panic=abort`, so no code here may panic.

mod accepted_unseen;
mod await_start;
mod config;
mod env_var;
mod executable_path;
mod hook_access;
mod hook_create;
mod hook_exec;
mod hook_getattrlist;
mod hook_open;
mod hook_posix_spawn;
mod hook_spawn_folder;
mod hook_stat;
mod in_place;
mod init;
mod path_base;
#[path = "../../src/protected_folders.rs"]
mod protected_folders;
#[path = "../../src/under_protected_folder.rs"]
mod under_protected_folder;
mod quietly;
mod record_args;
mod record_bytes;
mod record_exec;
mod record_read;
mod report_fd;
mod runtime;
mod signature;
mod sign;
mod spawn_folders;
mod start_folder;
mod started_by_test;
mod system_folders;
mod system_program;
mod signed_copy;
mod original_hash;
mod substitute;
mod sys;
#[path = "../../src/trace/macos/tool_image.rs"]
mod tool_image;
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
static INTERPOSE: [Interpose; 18] = [
    Interpose {
        replacement: hook_spawn_folder::hook_addchdir as *const (),
        original: hook_spawn_folder::posix_spawn_file_actions_addchdir_np as *const (),
    },
    Interpose {
        replacement: hook_spawn_folder::hook_destroy as *const (),
        original: hook_spawn_folder::posix_spawn_file_actions_destroy as *const (),
    },
    Interpose { replacement: hook_create::hook_mkdir as *const (), original: hook_create::mkdir as *const () },
    Interpose { replacement: hook_create::hook_mkdirat as *const (), original: hook_create::mkdirat as *const () },
    Interpose { replacement: hook_create::hook_mkdtemp as *const (), original: hook_create::mkdtemp as *const () },
    Interpose { replacement: hook_create::hook_mkstemp as *const (), original: hook_create::mkstemp as *const () },
    Interpose { replacement: hook_open::hook_fopen as *const (), original: hook_open::fopen as *const () },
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
