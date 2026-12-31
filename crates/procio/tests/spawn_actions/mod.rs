use std::ffi::{c_char, c_int, c_short, c_void, CString};
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::process::Command;
use std::ptr::{null, null_mut};

type Actions = *mut c_void;
type Attr = *mut c_void;

unsafe extern "C" {
    static environ: *const *const c_char;
    fn posix_spawn(pid: *mut c_int, path: *const c_char, actions: *const Actions, attr: *const Attr,
        argv: *const *const c_char, env: *const *const c_char) -> c_int;
    fn posix_spawn_file_actions_init(actions: *mut Actions) -> c_int;
    fn posix_spawn_file_actions_addchdir_np(actions: *mut Actions, path: *const c_char) -> c_int;
    fn posix_spawn_file_actions_addfchdir_np(actions: *mut Actions, fd: c_int) -> c_int;
    fn posix_spawn_file_actions_destroy(actions: *mut Actions) -> c_int;
    fn posix_spawnattr_init(attr: *mut Attr) -> c_int;
    fn posix_spawnattr_setflags(attr: *mut Attr, flags: c_short) -> c_int;
    fn posix_spawnattr_destroy(attr: *mut Attr) -> c_int;
    fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
}

pub(super) fn run(how: &str, command: &Command) {
    let program = CString::new(command.get_program().as_bytes()).unwrap();
    let args: Vec<CString> = std::iter::once(command.get_program()).chain(command.get_args())
        .map(|arg| CString::new(arg.as_bytes()).unwrap()).collect();
    let argv: Vec<*const c_char> = args.iter().map(|arg| arg.as_ptr()).chain(std::iter::once(null())).collect();
    let mut pid = 0;
    let mut actions: Actions = null_mut();
    let mut attr: Attr = null_mut();
    let inner = if how == "fchdir" { Some(File::open("inner").unwrap()) } else { None };
    unsafe {
        if how == "setexec" {
            assert_eq!(posix_spawnattr_init(&mut attr), 0);
            assert_eq!(posix_spawnattr_setflags(&mut attr, 0x0040), 0);
            let result = posix_spawn(&mut pid, program.as_ptr(), null(), &attr, argv.as_ptr(), environ);
            assert_eq!(posix_spawnattr_destroy(&mut attr), 0);
            panic!("POSIX_SPAWN_SETEXEC returned {result}");
        }
        assert_eq!(posix_spawn_file_actions_init(&mut actions), 0);
        match how {
            "fchdir" => assert_eq!(posix_spawn_file_actions_addfchdir_np(&mut actions, inner.as_ref().unwrap().as_raw_fd()), 0),
            "reinit" => {
                assert_eq!(posix_spawn_file_actions_addchdir_np(&mut actions, c"inner".as_ptr()), 0);
                assert_eq!(posix_spawn_file_actions_init(&mut actions), 0);
            }
            _ => unreachable!(),
        }
        assert_eq!(posix_spawn(&mut pid, program.as_ptr(), &actions, null(), argv.as_ptr(), environ), 0);
        let mut status = 0;
        assert_eq!(waitpid(pid, &mut status, 0), pid);
        assert_eq!(status, 0);
        assert_eq!(posix_spawn_file_actions_destroy(&mut actions), 0);
    }
}
