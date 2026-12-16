//! Every process a child started, whatever group it put itself in (ruling 87).
use std::collections::BTreeSet;
use std::process::Command;

/// The processes descended from one child, as seen so far: a descendant is kept once seen, so one whose parent ended
/// (adopted by init) is still ended with the rest.
#[derive(Default)]
pub struct Family {
    seen: BTreeSet<u32>,
}

impl Family {
    /// Adds every process now descended from `root` or from one already seen.
    pub fn look(&mut self, root: u32) {
        let table = table();
        let mut parents: BTreeSet<u32> = self.seen.iter().copied().chain([root]).collect();
        loop {
            let found: Vec<u32> = table.iter().filter(|(pid, ppid)| parents.contains(ppid) && !parents.contains(pid)).map(|(pid, _)| *pid).collect();
            if found.is_empty() {
                break;
            }
            parents.extend(found);
        }
        parents.remove(&root);
        self.seen.extend(parents.into_iter().filter(|pid| *pid > 1));
    }

    /// Ends every process seen, and those they started since, with SIGKILL: each is stopped first, so none can start
    /// another between the last look and the kill.
    #[cfg(unix)]
    pub fn end(&mut self, root: u32) {
        self.look(root);
        signal(&self.seen, libc::SIGSTOP);
        self.look(root);
        signal(&self.seen, libc::SIGSTOP);
        signal(&self.seen, libc::SIGKILL);
    }
}

#[cfg(unix)]
fn signal(pids: &BTreeSet<u32>, signal: libc::c_int) {
    for pid in pids.iter().filter_map(|pid| libc::pid_t::try_from(*pid).ok()) {
        // SAFETY: kill only sends a signal to one process.
        unsafe {
            libc::kill(pid, signal);
        }
    }
}

/// Each process's (pid, parent pid), from `ps`; empty when it cannot run.
fn table() -> Vec<(u32, u32)> {
    let Ok(out) = Command::new("ps").args(["-A", "-o", "pid=,ppid="]).output() else { return Vec::new() };
    String::from_utf8_lossy(&out.stdout).lines().filter_map(|line| {
        let mut fields = line.split_whitespace().map(str::parse::<u32>);
        Some((fields.next()?.ok()?, fields.next()?.ok()?))
    }).collect()
}
