use std::fs;
use std::os::unix::fs::MetadataExt;

use super::pipe_inode::pipe_inode;
use crate::{open_pipe::OpenPipe, pipe_holders::pipe_holders, Holder};

pub(crate) fn read_holders(fds: &[i32]) -> Vec<Holder> {
    let pipes: Vec<_> = fds.iter()
        .filter_map(|fd| fs::metadata(format!("/proc/self/fd/{fd}")).ok().map(|meta| meta.ino()))
        .collect();
    let mut open = Vec::new();
    let Ok(processes) = fs::read_dir("/proc") else { return vec![] };
    for process in processes.flatten() {
        let Ok(pid) = process.file_name().to_string_lossy().parse() else { continue };
        let Ok(name) = fs::read_to_string(process.path().join("comm")) else { continue };
        let Ok(files) = fs::read_dir(process.path().join("fd")) else { continue };
        for file in files.flatten() {
            let Ok(link) = fs::read_link(file.path()) else { continue };
            if let Some(pipe) = link.to_str().and_then(pipe_inode) {
                open.push(OpenPipe { pid, program: name.trim().to_owned(), pipe });
            }
        }
    }
    pipe_holders(&open, &pipes, std::process::id())
}
