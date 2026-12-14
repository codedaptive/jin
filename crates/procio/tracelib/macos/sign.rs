use crate::signature::{signature, Signature};
use std::ffi::{c_char, c_void, CString};
use std::fs::File;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

/// Use the real posix_spawn. Command calls posix_spawnp, which would re-enter
/// the hook and lose the trace. No test environment goes to the signing tool.
pub(super) fn sign(stage: &Path) -> io::Result<()> {
    extern "C" {
        fn posix_spawn_file_actions_init(actions: *mut *mut c_void) -> i32;
        fn posix_spawn_file_actions_addopen(
            actions: *mut *mut c_void,
            fd: i32,
            path: *const c_char,
            flags: i32,
            mode: u16,
        ) -> i32;
        fn posix_spawn_file_actions_destroy(actions: *mut *mut c_void) -> i32;
        fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
    }
    let path = CString::new(stage.as_os_str().as_bytes())?;
    let argv = [
        c"/usr/bin/codesign".as_ptr(),
        c"--force".as_ptr(),
        c"--preserve-metadata=identifier".as_ptr(),
        c"--sign".as_ptr(),
        c"-".as_ptr(),
        path.as_ptr(),
        ptr::null(),
    ];
    let mut pid = 0;
    let mut actions = ptr::null_mut();
    // SAFETY: Darwin's file actions are an opaque pointer, initialized once
    // and destroyed after spawn. The two arrays stay terminated and alive.
    let error = unsafe {
        let init = posix_spawn_file_actions_init(&mut actions);
        if init != 0 {
            return Err(io::Error::from_raw_os_error(init));
        }
        let mut rc = posix_spawn_file_actions_addopen(&mut actions, 2, c"/dev/null".as_ptr(), 1, 0);
        if rc == 0 {
            rc = crate::hook_posix_spawn::posix_spawn(
                &mut pid,
                argv[0],
                ptr::addr_of!(actions).cast(),
                ptr::null(),
                argv.as_ptr(),
                [ptr::null()].as_ptr(),
            );
        }
        posix_spawn_file_actions_destroy(&mut actions);
        rc
    };
    if error != 0 {
        return Err(io::Error::other(format!("cannot start codesign: {}", io::Error::from_raw_os_error(error))));
    }
    let mut status = 0;
    // SAFETY: pid is our child and status points to a writable integer.
    while unsafe { waitpid(pid, &mut status, 0) } < 0 {
        let e = io::Error::last_os_error();
        if e.kind() != io::ErrorKind::Interrupted {
            return Err(io::Error::other(format!("codesign: {e}")));
        }
    }
    if status != 0 {
        return Err(io::Error::other(format!("codesign failed (wait status {status})")));
    }
    if signature(&File::open(stage)?, true) != Some(Signature::Plain) {
        return Err(io::Error::other("codesign did not produce a traceable signature"));
    }
    Ok(())
}
