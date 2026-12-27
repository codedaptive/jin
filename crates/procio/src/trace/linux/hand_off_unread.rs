use std::fs;
use std::io;
use std::process::Child;
use std::time::Instant;

use super::hand_off::hand_off;
use super::traced_by::traced_by;
use crate::watched::Watched;
use crate::RunSpec;

pub(crate) fn hand_off_unread(spec: &RunSpec, child: &mut Child, start: Instant) -> Watched {
    if let Ok(pid) = i32::try_from(child.id()) {
        hand_off(pid, traced_by(read_status(pid)));
    }
    crate::watch_run::watch_run(spec, child, start, &|| vec![])
}

fn read_status(pid: i32) -> io::Result<(String, Vec<u8>)> {
    let tid = fs::read_link("/proc/thread-self")?
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(io::ErrorKind::InvalidData)?
        .to_owned();
    Ok((tid, fs::read(format!("/proc/{pid}/status"))?))
}
