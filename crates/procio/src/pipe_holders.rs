use crate::{open_pipe::OpenPipe, Holder};

pub(crate) fn pipe_holders(open: &[OpenPipe], pipes: &[u64], own: u32) -> Vec<Holder> {
    let mut holders: Vec<_> = open.iter()
        .filter(|fd| fd.pid > 1 && fd.pid != own && pipes.contains(&fd.pipe))
        .map(|fd| Holder { pid: fd.pid, program: fd.program.clone() })
        .collect();
    holders.sort_by_key(|h| h.pid);
    holders.dedup_by_key(|h| h.pid);
    holders
}
