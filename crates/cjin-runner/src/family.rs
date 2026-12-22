use std::collections::BTreeSet;

#[cfg(windows)]
use procio::process_parents as table;

#[derive(Default)]
pub struct Family {
    pub(crate) seen: BTreeSet<u32>,
    #[cfg(windows)]
    pub(crate) held: procio::HeldTree,
}

impl Family {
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
