use libc::{c_int, proc_fdinfo};
use std::mem::{size_of_val, MaybeUninit};

use crate::{open_pipe::OpenPipe, pipe_holders::pipe_holders, Holder};

const PROC_PIDFDPIPEINFO: c_int = 6;

#[repr(C)]
struct ProcFileInfo {
    fi_openflags: u32,
    fi_status: u32,
    fi_offset: i64,
    fi_type: i32,
    fi_guardflags: u32,
}

#[repr(C)]
struct PipeInfo {
    pipe_stat: libc::vinfo_stat,
    pipe_handle: u64,
    pipe_peerhandle: u64,
    pipe_status: i32,
    rfu_1: i32,
}

#[repr(C)]
struct PipeFdInfo {
    pfi: ProcFileInfo,
    pipeinfo: PipeInfo,
}

const _: () = assert!(size_of::<ProcFileInfo>() == 24);
const _: () = assert!(size_of::<PipeFdInfo>() == 184);

fn pipe_info(pid: i32, fd: i32) -> Option<PipeInfo> {
    let mut info = MaybeUninit::<PipeFdInfo>::zeroed();
    let size = size_of::<PipeFdInfo>() as c_int;
    // SAFETY: info has space for exactly size bytes of PROC_PIDFDPIPEINFO output.
    let n = unsafe { libc::proc_pidfdinfo(pid, fd, PROC_PIDFDPIPEINFO, info.as_mut_ptr().cast(), size) };
    if n != size {
        return None;
    }
    // SAFETY: the complete C structure was returned and contains only integer fields.
    Some(unsafe { info.assume_init() }.pipeinfo)
}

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

pub(crate) fn read_holders(fds: &[i32]) -> Vec<Holder> {
    let own = std::process::id();
    let pipes: Vec<_> = fds.iter().filter_map(|&fd| pipe_info(own as i32, fd))
        .map(|info| info.pipe_peerhandle).filter(|&handle| handle != 0).collect();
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
            if let Some(info) = pipe_info(pid, fd.proc_fd) {
                open.push(OpenPipe { pid: pid as u32, program: program.clone(), pipe: info.pipe_handle });
            }
        }
    }
    pipe_holders(&open, &pipes, own)
}
