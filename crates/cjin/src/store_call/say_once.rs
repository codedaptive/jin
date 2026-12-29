use super::{Named, StoreCall};

impl StoreCall {
    pub(super) fn say_once(&self, named: Named, line: String) {
        if self.named.lock().unwrap_or_else(|e| e.into_inner()).insert(named) {
            (self.say)(&line);
        }
    }
}

#[cfg(test)]
#[path = "say_once_tests.rs"]
mod tests;
