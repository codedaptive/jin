use crate::{Family, ProcessTable, RootBirth};

impl<P: ProcessTable> Family<P> {
    pub(crate) fn look(&mut self, root: u32) {
        let root_matches = match self.root {
            RootBirth::Unseen => match self.procs.live(root) {
                Some(live) => {
                    self.root = RootBirth::Born(live.born);
                    true
                }
                None => false,
            },
            RootBirth::Born(born) => self.procs.live(root).is_some_and(|live| live.born == born),
            RootBirth::Gone => false,
        };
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
