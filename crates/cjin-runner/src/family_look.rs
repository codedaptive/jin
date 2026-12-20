use crate::{Family, ProcessTable};

impl<P: ProcessTable> Family<P> {
    pub(crate) fn look(&mut self, root: u32) {
        let root_matches = self
            .procs
            .live(root)
            .is_some_and(|live| *self.root_born.get_or_insert(live.born) == live.born);
        self.seen.retain(|&pid, born| {
            self.procs.live(pid).is_some_and(|live| live.born == *born)
        });
        let table = self.procs.table();
        loop {
            let before = self.seen.len();
            for &(pid, ppid) in &table {
                let is_parent = |id| (root_matches && id == root) || self.seen.contains_key(&id);
                if pid <= 1 || pid == root || self.seen.contains_key(&pid) || !is_parent(ppid) {
                    continue;
                }
                if let Some(live) = self.procs.live(pid).filter(|p| is_parent(p.parent)) {
                    self.seen.insert(pid, live.born);
                }
            }
            if self.seen.len() == before {
                break;
            }
        }
    }
}
