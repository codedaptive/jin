use super::{Latch, Unusable};

impl Latch {
    pub fn held(&self) -> Option<Unusable> {
        self.lock().as_ref().map(|(error, _)| error.clone())
    }
}

#[cfg(test)]
#[path = "latch_held_tests.rs"]
mod tests;
