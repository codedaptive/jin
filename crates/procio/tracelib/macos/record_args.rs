use std::ffi::{c_char, CStr, OsStr};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::accepted_unseen::accepted_unseen;
use crate::config::Config;
use crate::hook_open::open;
use crate::in_place::in_place;
use crate::path_base::{descriptor_path, path_base};
use crate::started_by_test::started_by_test;
use crate::substitute::{caller_args, Substitute};
use crate::sys::{AT_FDCWD, O_CLOEXEC, O_EVTONLY};
use crate::write_record::write_record;

pub(crate) fn record_args(
    config: &Config, asked: *const c_char, sub: Option<&Substitute>, argv: *const *const c_char,
    folder: Option<&CStr>,
) {
    if asked.is_null() || argv.is_null() {
        return;
    }
    // SAFETY: a non-null program path given to execve or posix_spawn is a NUL-terminated string, alive for the call.
    let asked = unsafe { CStr::from_ptr(asked) };
    let program = sub.and_then(|s| s.original.as_deref()).unwrap_or(asked);
    let program = Path::new(OsStr::from_bytes(program.to_bytes()));
    let untraced = sub.is_some_and(|s| s.untraced) || accepted_unseen(config, program);
    if !untraced && !(started_by_test() && runs_in_place(program)) {
        return;
    }
    let start = match folder {
        Some(folder) => match start_base(folder) {
            Some(base) => Some(base),
            None => return config.lost(),
        },
        None => None,
    };
    for arg in caller_args(argv).iter().skip(1) {
        let bytes = arg.to_bytes();
        let joined = bytes.iter().position(|b| *b == b'=').map(|at| &bytes[at + 1..]);
        for path in std::iter::once(bytes).chain(joined) {
            record_file(config, start.as_deref(), path);
        }
    }
}

fn runs_in_place(program: &Path) -> bool {
    let Ok(file) = std::fs::File::open(program) else { return false };
    descriptor_path(file.as_raw_fd()).is_some_and(|real| in_place(program, Path::new(OsStr::from_bytes(&real))))
}

fn start_base(folder: &CStr) -> Option<Vec<u8>> {
    // SAFETY: the folder is a NUL-terminated string and these flags need no mode argument.
    let fd = unsafe { open(folder.as_ptr(), O_EVTONLY | O_CLOEXEC) };
    if fd < 0 {
        return None;
    }
    // SAFETY: this call owns the newly opened descriptor.
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    descriptor_path(fd.as_raw_fd())
}

fn record_file(config: &Config, start: Option<&[u8]>, path: &[u8]) {
    let Ok(path) = std::ffi::CString::new(path) else { return };
    let absolute = path.as_bytes().starts_with(b"/");
    let full = match start {
        Some(start) if !absolute => Path::new(OsStr::from_bytes(start)).join(OsStr::from_bytes(path.as_bytes())),
        _ => Path::new(OsStr::from_bytes(path.as_bytes())).to_owned(),
    };
    if path.is_empty() || !std::fs::metadata(&full).is_ok_and(|m| m.is_file()) {
        return;
    }
    let base = match start {
        Some(start) if !absolute => Some(start.to_vec()),
        _ => path_base(AT_FDCWD, &path),
    };
    match base {
        Some(base) => write_record(config, b'R', &[&base, path.as_bytes()]),
        None => config.lost(),
    }
}
