mod accepted_unseen;
mod await_start;
mod config;
mod env_var;
mod executable_path;
mod hook_access;
mod hook_addchdir;
mod hook_addfchdir;
mod hook_create;
mod hook_destroy;
mod hook_exec;
mod hook_getattrlist;
mod hook_init;
mod hook_open;
mod hook_posix_spawn;
mod hook_remove;
mod hook_rename;
mod hook_stat;
mod in_place;
mod init;
mod keeps_out;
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
mod remember;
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
mod slot;
mod original_hash;
mod substitute;
mod sys;
#[path = "../../src/trace/macos/tool_image.rs"]
mod tool_image;
#[path = "../../src/trace/macos/trace_env.rs"]
mod trace_env;
mod traced_envp;
mod write_read;
mod write_record;

#[repr(C)]
struct Interpose {
    replacement: *const (),
    original: *const (),
}

unsafe impl Sync for Interpose {}

#[used]
#[link_section = "__DATA,__interpose"]
static INTERPOSE: [Interpose; 26] = [
    Interpose { replacement: hook_remove::hook_unlink as *const (), original: sys::unlink as *const () },
    Interpose { replacement: hook_remove::hook_unlinkat as *const (), original: hook_remove::unlinkat as *const () },
    Interpose { replacement: hook_remove::hook_rmdir as *const (), original: hook_remove::rmdir as *const () },
    Interpose { replacement: hook_rename::hook_rename as *const (), original: hook_rename::rename as *const () },
    Interpose { replacement: hook_rename::hook_renameat as *const (), original: hook_rename::renameat as *const () },
    Interpose {
        replacement: hook_rename::hook_renameatx_np as *const (),
        original: hook_rename::renameatx_np as *const (),
    },
    Interpose {
        replacement: hook_addchdir::hook_addchdir as *const (),
        original: hook_addchdir::posix_spawn_file_actions_addchdir_np as *const (),
    },
    Interpose {
        replacement: hook_addfchdir::hook_addfchdir as *const (),
        original: hook_addfchdir::posix_spawn_file_actions_addfchdir_np as *const (),
    },
    Interpose {
        replacement: hook_destroy::hook_destroy as *const (),
        original: hook_destroy::posix_spawn_file_actions_destroy as *const (),
    },
    Interpose {
        replacement: hook_init::hook_init as *const (),
        original: hook_init::posix_spawn_file_actions_init as *const (),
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
