//! `record_exec`: the launch record for a program a process is about to run.

use std::ffi::{c_char, CStr};

use crate::config::Config;
use crate::path_base::path_base;
use crate::substitute::Substitute;
use crate::sys::AT_FDCWD;
use crate::write_record::write_record;

/// Records the image that runs. Every substitution keeps the original program or script
/// so a nested trace without tools can name it even when the copy starts.
pub(crate) fn record_exec(config: &Config, pid: u32, asked: *const c_char, sub: Option<&Substitute>) {
    if asked.is_null() {
        return;
    }
    // SAFETY: a non-null program path given to execve or posix_spawn is a NUL-terminated string, alive for the call.
    let asked = unsafe { CStr::from_ptr(asked) };
    let asked = sub.and_then(|s| s.original.as_deref()).unwrap_or(asked);
    let program = sub.map_or(asked, |s| s.path.as_c_str());
    // Both relative names use the same working directory.
    let relative = if asked.to_bytes().starts_with(b"/") { program } else { asked };
    let Some(base) = path_base(AT_FDCWD, relative) else {
        return config.lost();
    };
    let pid = pid.to_string();
    if let Some(error) = sub.and_then(|s| s.failure.as_ref()) {
        record_tool(config, b'D', [pid.as_bytes(), error.as_bytes(), &base, asked.to_bytes()]);
    } else if sub.is_some_and(|s| s.original.is_some()) {
        record_tool(config, b'Y', [pid.as_bytes(), program.to_bytes(), &base, asked.to_bytes()]);
    } else if sub.is_some() {
        write_record(config, b'Y', &[pid.as_bytes(), program.to_bytes(), &base, asked.to_bytes()]);
    } else {
        write_record(config, b'X', &[pid.as_bytes(), program.to_bytes(), &base]);
    }
}

/// A failure to start a prepared copy must not look like an ordinary missing executable.
pub(crate) fn failed_copy(config: &Config, sub: Option<&Substitute>, error: i32) {
    let Some(sub) = sub else { return };
    let Some(original) = sub.original.as_deref() else {
        return;
    };
    if original == sub.path.as_c_str() {
        return;
    }
    let Some(base) = path_base(AT_FDCWD, original) else {
        return config.lost();
    };
    let error = format!("cannot start traced copy: {}", std::io::Error::from_raw_os_error(error));
    write_record(
        config,
        b'D',
        &[&std::process::id().to_string().into_bytes(), error.as_bytes(), &base, original.to_bytes()],
    );
}

/// An inner run can install its own temporary programs and remove them before
/// its caller returns. Only that run owns those copies. Enclosing runs still
/// observe the read and check the actual child's start, or just the read if
/// preparation failed and no child ran.
fn record_tool(config: &Config, kind: u8, fields: [&[u8]; 4]) {
    use crate::record_bytes::record_bytes;
    use std::ffi::OsStr;
    use std::os::fd::AsRawFd;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    let Some((owner, outer)) = config.reports.split_last() else { return };
    let [pid, image, base, original] = fields;
    let original_path = Path::new(OsStr::from_bytes(original));
    let local_copy = |temp: &Path, require_tools: bool| {
        if !temp.is_absolute() || temp.parent().is_none() {
            return false;
        }
        let Ok(dir) = std::fs::File::open(temp) else { return false };
        let Some(bytes) = crate::path_base::descriptor_path(dir.as_raw_fd()) else { return false };
        let real = Path::new(OsStr::from_bytes(&bytes));
        let local = |p: &Path| (p.starts_with(temp) || p.starts_with(&real))
            && !p.components().any(|c| c == std::path::Component::ParentDir);
        local(original_path) && (!require_tools || config.tools.as_deref().is_some_and(local))
    };
    // The inner runner cleans its test's TMPDIR before the enclosing trace can
    // rehash a stub there. Its own tools can be in a separate state folder.
    let generated = !outer.is_empty() && (
        owner.folder.parent().and_then(Path::parent).is_some_and(|temp| local_copy(temp, true))
        || std::env::var_os("TMPDIR").is_some_and(|tmp| local_copy(Path::new(&tmp), false))
    );
    // A rejected preparation started no child. Only its owner refused the launch.
    if !generated && kind != b'D' {
        return write_record(config, kind, &fields);
    }
    owner.append(&record_bytes(kind, &fields));
    for report in outer {
        report.append(&record_bytes(b'R', &[base, original]));
        if kind == b'Y' {
            report.append(&record_bytes(b'X', &[pid, image, base]));
        }
    }
}
