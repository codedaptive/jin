use cjin_store::{Deadline, Unusable};
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) struct StoreCall {
    deadline: Deadline,
    said: AtomicBool,
    say: Box<dyn Fn(&str) + Send + Sync>,
}

impl StoreCall {
    pub(crate) fn new() -> StoreCall {
        Self::saying(|line| eprintln!("cjin: {line}"))
    }

    pub(crate) fn saying(say: impl Fn(&str) + Send + Sync + 'static) -> StoreCall {
        Self {
            deadline: Deadline::new(Deadline::DEFAULT),
            said: AtomicBool::new(false),
            say: Box::new(say),
        }
    }

    pub(crate) fn deadline(&self) -> Deadline {
        self.deadline.clone()
    }

    pub(crate) fn missing(&self, why: &str) {
        if self.said.swap(true, Ordering::SeqCst) {
            return;
        }
        let reason = Unusable::of(why).map_or_else(|| why.strip_prefix("4:").unwrap_or(why).to_owned(), |e| e.reason);
        (self.say)(&format!(
            "Jin cannot use its store for this call ({reason}): what it would answer runs fresh, and this call saves nothing to it."
        ));
    }

    pub(crate) fn unusable(&self) -> bool {
        self.said.load(Ordering::SeqCst)
    }

    pub(crate) fn or_missing<T: Default>(&self, use_store: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        if self.unusable() {
            return Ok(T::default());
        }
        match use_store() {
            Err(e) if Unusable::of(&e).is_some() => {
                self.missing(&e);
                Ok(T::default())
            }
            result => result,
        }
    }
}

#[cfg(test)]
#[path = "store_call_tests.rs"]
mod tests;
