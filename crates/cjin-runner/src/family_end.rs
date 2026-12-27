#[cfg(unix)]
use std::collections::BTreeMap;

use crate::Family;

impl Family {
    #[cfg(unix)]
    pub fn end(&mut self, root: u32) {
        self.look(root);
        signal(&self.seen, libc::SIGSTOP);
        self.look(root);
        signal(&self.seen, libc::SIGSTOP);
        signal(&self.seen, libc::SIGKILL);
    }

    #[cfg(windows)]
    pub fn end(&mut self, root: u32) {
        self.held.end();
        for _ in 0..2 {
            for (pid, started) in descendants(root) {
                procio::end_process(pid, started);
            }
        }
    }
}

#[cfg(windows)]
fn descendants(root: u32) -> Vec<(u32, u64)> {
    let Some(started) = procio::process_started(root) else { return Vec::new() };
    let mut seen = std::collections::BTreeSet::from([root]);
    let mut found = Vec::new();
    let table = procio::process_parents();
    let mut pending = vec![(root, started)];
    while let Some((parent, parent_started)) = pending.pop() {
        for &(pid, ppid) in &table {
            if ppid != parent || pid == ppid || seen.contains(&pid) {
                continue;
            }
            let Some(time) = procio::process_started(pid).filter(|&t| t >= parent_started) else { continue };
            seen.insert(pid);
            found.push((pid, time, parent));
            pending.push((pid, time));
        }
    }
    let now = procio::process_parents();
    let mut kept = std::collections::BTreeSet::from([root]);
    let mut ended = Vec::new();
    for (pid, time, parent) in found {
        if kept.contains(&parent) && now.contains(&(pid, parent)) {
            kept.insert(pid);
            ended.push((pid, time));
        }
    }
    ended
}

#[cfg(unix)]
pub(crate) fn signal(seen: &BTreeMap<u32, u128>, signal: libc::c_int) {
    for pid in still_same(seen, &procio::process_start_at) {
        let Ok(pid) = libc::pid_t::try_from(pid) else { continue };
        // SAFETY: kill only sends a signal to one process.
        unsafe {
            libc::kill(pid, signal);
        }
    }
}

#[cfg(unix)]
fn still_same<'a>(
    seen: &'a BTreeMap<u32, u128>, start: &'a dyn Fn(u32) -> Option<u128>,
) -> impl Iterator<Item = u32> + 'a {
    seen.iter().filter_map(move |(&pid, &time)| (start(pid) == Some(time)).then_some(pid))
}

#[cfg(all(test, unix))]
#[path = "family_end_tests.rs"]
mod tests;
