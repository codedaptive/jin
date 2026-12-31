use libc::{c_int, proc_fdinfo};
use std::mem::size_of_val;

use super::pipe_info::pipe_info;

use crate::{open_pipe::OpenPipe, pipe_holders::pipe_holders, Holder};

fn list<T: Copy>(empty: T, read: impl Fn(&mut [T], c_int) -> c_int) -> Vec<T> {
    let mut rows = vec![empty; 64];
    loop {
        let Ok(bytes) = c_int::try_from(size_of_val(rows.as_slice())) else { return vec![] };
        let count = read(&mut rows, bytes).max(0) as usize;
        if count < rows.len() - 1 {
            rows.truncate(count);
            return rows;
        }
        rows.resize(rows.len() * 2, empty);
    }
}

fn descriptors(pid: i32) -> Vec<proc_fdinfo> {
    list(proc_fdinfo { proc_fd: 0, proc_fdtype: 0 }, |fds, bytes| {
        // SAFETY: fds is a writable array of proc_fdinfo with the supplied byte length.
        let n = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, fds.as_mut_ptr().cast(), bytes) };
        n / libc::PROC_PIDLISTFD_SIZE
    })
}

fn program(pid: i32) -> Option<String> {
    let mut buf = [0u8; 256];
    // SAFETY: buf is writable for the length passed to proc_name.
    let n = unsafe { libc::proc_name(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    if n <= 0 {
        return None;
    }
    Some(String::from_utf8_lossy(&buf[..n as usize]).trim_end_matches('\0').to_owned())
}

pub(crate) fn read_holders(pipes: &[u64]) -> Vec<Holder> {
    let own = std::process::id();
    if pipes.is_empty() {
        return vec![];
    }
    let pids = list(0i32, |ids, bytes| {
        // SAFETY: ids holds bytes bytes of writable pid_t storage.
        unsafe { libc::proc_listallpids(ids.as_mut_ptr().cast(), bytes) }
    });
    let mut open = Vec::new();
    for pid in pids {
        let Some(program) = program(pid) else { continue };
        for fd in descriptors(pid) {
            if fd.proc_fdtype != libc::PROX_FDTYPE_PIPE as u32 {
                continue;
            }
            if let Some((pipe, _)) = pipe_info(pid, fd.proc_fd) {
                open.push(OpenPipe { pid: pid as u32, program: program.clone(), pipe });
            }
        }
    }
    pipe_holders(&open, pipes, own)
}

#[cfg(test)]
#[path = "read_holders_tests.rs"]
mod tests;
