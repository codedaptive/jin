use std::collections::BTreeMap;
use std::sync::Mutex;

pub(crate) fn once<K: Ord, V: Clone>(memo: &Mutex<BTreeMap<K, V>>, key: K, make: impl FnOnce() -> V) -> V {
    let lock = || memo.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(value) = lock().get(&key) {
        return value.clone();
    }
    let value = make();
    lock().entry(key).or_insert(value).clone()
}

#[cfg(test)]
#[path = "once_tests.rs"]
mod tests;
