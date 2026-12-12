use std::io;
use std::time::Duration;

use crate::key::ReceiptKey;
use crate::lookup::{class_of, narrowing_admits, Class, Narrowing};
use crate::receipt::{key_of, RunScope};

use super::Store;

impl Store {
    #[allow(clippy::too_many_arguments)]
    pub fn write_back_reach_locked_parallel(
        &mut self,
        id: &str,
        key: &ReceiptKey,
        narrowing: &Narrowing,
        base: &str,
        parallel: bool,
        interval: Duration,
        on_wait: &mut dyn FnMut(Duration),
    ) -> io::Result<bool> {
        if !self.receipt(id).is_some_and(|stored| narrowing_admits(&stored.receipt, narrowing)) {
            return Ok(false);
        }
        self.write_back_when(
            id,
            parallel,
            interval,
            on_wait,
            &|stored| {
                stored.scope == RunScope::Reach
                    && class_of(stored) == Some(Class::Reach(base))
                    && key_of(&stored.receipt) == *key
                    && narrowing_admits(&stored.receipt, narrowing)
            },
            &|later| matches!(class_of(later), Some(Class::Whole)) || class_of(later) == Some(Class::Reach(base)),
        )
    }
}
