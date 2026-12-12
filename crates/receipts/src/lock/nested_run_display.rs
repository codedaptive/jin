use std::fmt;

use super::NestedRun;

impl fmt::Display for NestedRun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "started inside the ccjin run with pid {}, which holds the lock {}, in the same folder: \
             run the inner command directly or in another checkout",
            self.holder,
            self.lock
        )
    }
}
