use libc::c_int;
use std::mem::MaybeUninit;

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

pub(crate) fn pipe_info(pid: i32, fd: i32) -> Option<(u64, u64)> {
    let mut info = MaybeUninit::<PipeFdInfo>::zeroed();
    let size = size_of::<PipeFdInfo>() as c_int;
    // SAFETY: info has space for exactly size bytes of PROC_PIDFDPIPEINFO output.
    let n = unsafe { libc::proc_pidfdinfo(pid, fd, PROC_PIDFDPIPEINFO, info.as_mut_ptr().cast(), size) };
    if n != size {
        return None;
    }
    // SAFETY: the complete C structure was returned and contains only integer fields.
    let pipe = unsafe { info.assume_init() }.pipeinfo;
    Some((pipe.pipe_handle, pipe.pipe_peerhandle))
}
