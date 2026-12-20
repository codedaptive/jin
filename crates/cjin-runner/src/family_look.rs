use crate::{Family, ProcessTable};
use std::collections::BTreeSet;
use std::time::Duration;

impl<P: ProcessTable> Family<P> {
    pub(crate) fn look(&mut self, root: u32) {
        let table = self.procs.table();
        let mut parents: BTreeSet<u32> = self.seen.keys().copied().chain([root]).collect();
        loop {
            let found: Vec<u32> = table.iter()
                .filter(|(pid, ppid)| parents.contains(ppid) && !parents.contains(pid))
                .map(|(pid, _)| *pid)
                .collect();
            if found.is_empty() {
                break;
            }
            parents.extend(found);
        }
        parents.remove(&root);
        for pid in parents.into_iter().filter(|pid| *pid > 1) {
            self.seen.entry(pid).or_insert_with(|| self.procs.live(pid).map_or(Duration::ZERO, |p| p.born));
        }
    }
}
