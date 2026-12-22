#[cfg(any(unix, test))]
use std::ffi::OsString;
use std::ffi::{c_int, c_uint};
use std::process::Command;

#[cfg(unix)]
fn kept_fds(command: &Command, inherits_env: bool) -> Vec<c_int> {
    let mut kept = Vec::new();
    for name in ["MAKEFLAGS", "CARGO_MAKEFLAGS"] {
        let inherited;
        let flags = match command.get_envs().find(|&(key, _)| key == name) {
            Some((_, value)) => value,
            None if inherits_env => {
                inherited = std::env::var_os(name);
                inherited.as_deref()
            }
            None => None,
        };
        if let Some(value) = flags {
            kept.extend(crate::jobserver_fds::jobserver_fds(value, |fd| {
                // SAFETY: F_GETFD takes a scalar descriptor and returns -1 for a closed descriptor.
                unsafe { libc::fcntl(fd, libc::F_GETFD) != -1 }
            }));
        }
    }
    kept.sort_unstable();
    kept.dedup();
    kept
}

#[cfg(any(unix, test))]
pub(super) fn ranges_around(kept: &[c_int]) -> Vec<(c_uint, c_uint)> {
    let mut ranges = Vec::new();
    let mut first = 3;
    for &fd in kept {
        let skip = fd.unsigned_abs();
        if first < skip {
            ranges.push((first, skip - 1));
        }
        first = skip + 1;
    }
    ranges.push((first, c_uint::MAX));
    ranges
}

pub fn seal_fds_with(
    command: &mut Command,
    close_range: fn(c_uint, c_uint) -> c_int,
    inherits_env: bool,
) -> &mut Command {
    #[cfg(not(unix))]
    let _ = (close_range, inherits_env);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;

        let kept = kept_fds(command, inherits_env);
        let ranges = ranges_around(&kept);
        let mut fds = open_fds();
        fds.retain(|fd| !kept.contains(fd));
        // SAFETY: The callback must be async-signal-safe; the child otherwise only borrows the lists and calls fcntl.
        unsafe {
            command.pre_exec(move || {
                if ranges.iter().all(|&(first, last)| close_range(first, last) == 0) {
                    return Ok(());
                }
                for &fd in &fds {
                    let flags = libc::fcntl(fd, libc::F_GETFD);
                    if flags >= 0 && flags & libc::FD_CLOEXEC == 0 {
                        libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC);
                    }
                }
                Ok(())
            });
        }
    }
    command
}

#[cfg(unix)]
fn open_fds() -> Vec<c_int> {
    let directory = if cfg!(target_os = "linux") { "/proc/self/fd" } else { "/dev/fd" };
    match std::fs::read_dir(directory).and_then(|entries| {
        entries.map(|entry| entry.map(|file| file.file_name())).collect::<std::io::Result<Vec<_>>>()
    }) {
        Ok(names) => fd_numbers(names),
        Err(_) => Vec::new(),
    }
}

#[cfg(any(unix, test))]
pub(super) fn fd_numbers(names: impl IntoIterator<Item = OsString>) -> Vec<c_int> {
    let mut fds: Vec<c_int> = names
        .into_iter()
        .filter_map(|name| {
            let text = name.to_str()?;
            text.bytes().all(|byte| byte.is_ascii_digit()).then(|| text.parse().ok())?
        })
        .filter(|&fd| fd >= 3)
        .collect();
    fds.sort_unstable();
    fds
}
