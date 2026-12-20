use crate::{Family, ProcessTable};
use std::collections::BTreeMap;

impl<P: ProcessTable> Family<P> {
    pub(crate) fn look(&mut self, root: u32) {
        self.keep_live_members(root);
        let table = self.procs.table();
        loop {
            let before = self.seen.len();
            for &(pid, ppid) in &table {
                let in_family = |id| id == root || self.seen.contains_key(&id);
                if pid <= 1 || in_family(pid) || !in_family(ppid) {
                    continue;
                }
                if let Some(live) = self.procs.live(pid).filter(|p| in_family(p.parent)) {
                    self.seen.insert(pid, live.born);
                }
            }
            if self.seen.len() == before {
                break;
            }
        }
    }

    fn keep_live_members(&mut self, root: u32) {
        let mut parents = BTreeMap::new();
        for (&pid, &born) in &self.seen {
            if let Some(live) = self.procs.live(pid).filter(|p| p.born == born) {
                parents.insert(pid, live.parent);
            }
        }
        loop {
            self.seen.retain(|pid, _| parents.contains_key(pid));
            parents.retain(|_, parent| {
                *parent == root || *parent == 1 || self.seen.contains_key(parent)
            });
            if parents.len() == self.seen.len() {
                break;
            }
        }
    }
}
