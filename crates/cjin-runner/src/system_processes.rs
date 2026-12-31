use crate::ProcessTable;
use std::process::Command;

#[derive(Default)]
pub(crate) struct SystemProcesses;

impl ProcessTable for SystemProcesses {
    fn table(&self) -> Vec<(u32, u32)> {
        let Ok(out) = Command::new("ps").args(["-A", "-o", "pid=,ppid="]).output() else { return Vec::new() };
        String::from_utf8_lossy(&out.stdout).lines().filter_map(|line| {
            let mut fields = line.split_whitespace().map(str::parse::<u32>);
            Some((fields.next()?.ok()?, fields.next()?.ok()?))
        }).collect()
    }

    #[cfg(unix)]
    fn live(&self, pid: u32) -> Option<procio::LiveProcess> {
        procio::read_live_process(pid)
    }

    #[cfg(not(unix))]
    fn live(&self, _pid: u32) -> Option<procio::LiveProcess> {
        None
    }

    #[cfg(unix)]
    fn signal(&self, pid: u32, signal: i32) {
        let Ok(pid) = libc::pid_t::try_from(pid) else { return };
        // SAFETY: kill only sends a signal to one process.
        unsafe {
            libc::kill(pid, signal);
        }
    }
}
