use std::collections::{BTreeMap, BTreeSet};

#[cfg(windows)]
use procio::process_parents as table;

#[derive(Default)]
pub struct Family {
    pub(crate) root: Option<(u32, u128)>,
    pub(crate) seen: BTreeMap<u32, u128>,
    #[cfg(windows)]
    pub(crate) held: procio::HeldTree,
}

impl Family {
    pub fn look(&mut self, root: u32) {
        self.look_in(root, &table(), table, &procio::process_start_at);
    }

    fn look_in(
        &mut self, root: u32, table: &[(u32, u32)], again: impl FnOnce() -> Vec<(u32, u32)>,
        start: &dyn Fn(u32) -> Option<u128>,
    ) {
        let Some((pid, started)) = self.root else { return };
        if pid != root || pid <= 1 {
            return;
        }
        let mut parents = self.seen.clone();
        parents.insert(root, started);
        parents.retain(|&pid, time| start(pid) == Some(*time));
        let found = candidates(table, parents.keys().copied().collect(), &self.seen, root, start);
        if found.is_empty() {
            return;
        }
        let now = again();
        parents.retain(|&pid, time| start(pid) == Some(*time));
        for (pid, parent, time) in found {
            if parents.contains_key(&parent) && now.contains(&(pid, parent)) && start(pid) == Some(time) {
                parents.insert(pid, time);
                self.seen.insert(pid, time);
            }
        }
    }
}

fn candidates(
    table: &[(u32, u32)], mut pending: Vec<u32>, seen: &BTreeMap<u32, u128>, root: u32,
    start: &dyn Fn(u32) -> Option<u128>,
) -> Vec<(u32, u32, u128)> {
    let mut visited: BTreeSet<_> = seen.keys().copied().chain([root]).collect();
    let mut found = Vec::new();
    while let Some(parent) = pending.pop() {
        for &(pid, ppid) in table {
            if ppid != parent || pid <= 1 || !visited.insert(pid) {
                continue;
            }
            if let Some(time) = start(pid) {
                found.push((pid, parent, time));
                pending.push(pid);
            }
        }
    }
    found
}

#[cfg(unix)]
fn table() -> Vec<(u32, u32)> {
    let cmd = procio::Cmd { args: ["-A", "-o", "pid=,ppid="].map(Into::into).into(), ..procio::Cmd::new("ps") };
    let Ok(out) = procio::command_for(&cmd, None, &[], false).output() else { return Vec::new() };
    String::from_utf8_lossy(&out.stdout).lines().filter_map(|line| {
        let mut fields = line.split_whitespace().map(str::parse::<u32>);
        Some((fields.next()?.ok()?, fields.next()?.ok()?))
    }).collect()
}

#[cfg(test)]
#[path = "family_tests.rs"]
mod tests;
