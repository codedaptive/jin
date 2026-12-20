use std::collections::BTreeMap;
use std::sync::Mutex;

pub(crate) fn once<K: Ord, V: Clone, E>(
    memo: &Mutex<BTreeMap<K, V>>, key: K, make: impl FnOnce() -> Result<V, E>,
) -> Result<V, E> {
    let lock = || memo.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(value) = lock().get(&key) {
        return Ok(value.clone());
    }
    let value = make()?;
    Ok(lock().entry(key).or_insert(value).clone())
}

#[cfg(test)]
#[path = "once_tests.rs"]
mod tests;
