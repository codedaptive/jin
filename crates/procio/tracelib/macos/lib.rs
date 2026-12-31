mod accepted_unseen;
mod await_start;
mod caller_args;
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
mod init;
mod path_base;
mod protected;
#[path = "../../src/protected_folders.rs"]
mod protected_folders;
#[path = "../../src/under_protected_folder.rs"]
mod under_protected_folder;
mod quietly;
mod record_args;
mod record_bytes;
mod record_exec;
mod record_read;
mod replaced_root;
mod report_fd;
mod spawn_folders;
mod start_folder;
mod started_by_test;
mod system_folders;
mod sys;
#[path = "../../src/trace/macos/system_protects.rs"]
mod system_protects;
#[path = "../../src/trace/macos/trace_env.rs"]
mod trace_env;
mod traced_envp;
mod watch;
mod watch_decision;
mod watch_of;
mod without_marker;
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
