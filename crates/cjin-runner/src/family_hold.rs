use std::process::Child;

use crate::Family;

impl Family {
    pub fn hold(&mut self, child: &Child) {
        self.held = procio::HeldTree::hold(child).unwrap_or_default();
    }
}
