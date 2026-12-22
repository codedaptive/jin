use std::process::Child;

use crate::reap::Reap;

impl Reap for Child {
    fn kill(&mut self) {
        let _ = Child::kill(self);
    }

    fn wait(&mut self) {
        let _ = Child::wait(self);
    }
}
