//! Publish only a complete, locally signed image. The installed file is opened read-only.
use crate::signature::hardened;
use crate::tool_image::HARDENED;
use std::ffi::OsStr;
use std::ffi::{c_char, c_void, CString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{symlink, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};

/// Hash the same bytes that go to codesign, even if the installed path is replaced.
pub(super) fn signed_copy(tools: &Path, name: &OsStr, mut file: File, link: bool) -> io::Result<PathBuf> {
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let hash = crate::tool_image::content_hash(&bytes)?;
    let dir = tools.join(HARDENED).join(hash);
    let copy = dir.join(name);
    if copy.is_file() {
        if copy.is_symlink()
            || copy.metadata()?.permissions().mode() & 0o100 == 0
            || hardened(&File::open(&copy)?) != Some(false)
        {
            return Err(io::Error::other("the cached copy has no traceable signature"));
        }
    } else {
        fs::create_dir_all(&dir)?;
        let stage = staging(&dir);
        let mut out = OpenOptions::new().write(true).create_new(true).mode(0o700).open(&stage)?;
        let publish = || {
            out.write_all(&bytes)?;
            drop(out);
            sign(&stage)?;
            fs::set_permissions(&stage, fs::Permissions::from_mode(0o500))?;
            fs::rename(&stage, &copy)
        };
        if let Err(error) = publish() {
            let _ = fs::remove_file(stage);
            return Err(error);
        }
    }
    if link {
        publish_link(tools, name, &copy)?;
    }
    Ok(copy)
}

/// A link is only a PATH convenience. Never replace a pinned Homebrew tool.
fn publish_link(tools: &Path, name: &OsStr, copy: &Path) -> io::Result<()> {
    let alias = tools.join(name);
    match fs::read_link(&alias) {
        Ok(current) if current == copy || !current.starts_with(tools.join(HARDENED)) => Ok(()),
        Ok(_) => {
            let stage = staging(tools);
            symlink(copy, &stage)?;
            let result = fs::rename(&stage, &alias);
            if result.is_err() {
                let _ = fs::remove_file(stage);
            }
            result
        }
        Err(_) => match symlink(copy, &alias) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            result => result,
        },
    }
}

fn staging(dir: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    dir.join(format!(".sign-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)))
}

/// Use the real posix_spawn. Command calls posix_spawnp, which would re-enter
/// the hook and lose the trace. No test environment goes to the signing tool.
fn sign(stage: &Path) -> io::Result<()> {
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
    if hardened(&File::open(stage)?) != Some(false) {
        return Err(io::Error::other("codesign did not produce a traceable signature"));
    }
    Ok(())
}
