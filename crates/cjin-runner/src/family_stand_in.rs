use crate::ProcessTable;
#[cfg(unix)]
use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Processes {
    pub rows: Vec<(u32, u32)>,
    pub lives: BTreeMap<u32, procio::LiveProcess>,
    #[cfg(unix)]
    pub sent: RefCell<Vec<(u32, i32)>>,
}

impl ProcessTable for Processes {
    fn table(&self) -> Vec<(u32, u32)> {
        self.rows.clone()
    }

    fn live(&self, pid: u32) -> Option<procio::LiveProcess> {
        self.lives.get(&pid).copied()
    }

    #[cfg(unix)]
    fn signal(&self, pid: u32, signal: i32) {
        self.sent.borrow_mut().push((pid, signal));
    }
}
