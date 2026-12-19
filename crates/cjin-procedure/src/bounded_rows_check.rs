use crate::bounded_rows::{BoundedRows, UNCHECKED};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::PoisonError;
use std::time::Duration;

impl BoundedRows<'_> {
    pub(super) fn check(&self, kind: &str, name: &str, hash: Option<&str>, read: impl FnOnce() -> String) -> String {
        let path = (kind.to_owned(), name.to_owned());
        if !self.armed.load(Relaxed) {
            if self.missed.lock().unwrap_or_else(PoisonError::into_inner).contains(&path) {
                return UNCHECKED.into();
            }
            return read();
        }
        let key = (path, hash.map(str::to_owned));
        let spent = Duration::from_nanos(self.spent.load(Relaxed));
        if spent >= self.budget {
            if let Some(answer) = self.memo.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
                return answer.clone();
            }
            self.missed.lock().unwrap_or_else(PoisonError::into_inner).insert(key.0);
            self.fired.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(|| {
                let (node, level) = self.position.lock().unwrap_or_else(PoisonError::into_inner).clone();
                (node, level, spent.as_secs_f64())
            });
            return UNCHECKED.into();
        }
        let start = (self.clock)();
        let answer = read();
        let elapsed = (self.clock)().saturating_sub(start);
        let nanos = u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX);
        self.memo.lock().unwrap_or_else(PoisonError::into_inner).insert(key, answer.clone());
        self.spent.update(Relaxed, Relaxed, |spent| spent.saturating_add(nanos));
        answer
    }
}
