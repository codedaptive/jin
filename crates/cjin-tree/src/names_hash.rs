use sha2::{Digest, Sha256};

pub fn names_hash<'a>(entries: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> String {
    let mut entries: Vec<_> = entries.into_iter().collect();
    entries.sort_unstable();
    let mut hash = Sha256::new();
    for (name, target) in entries {
        hash.update((name.len() as u64).to_le_bytes());
        hash.update(name.as_bytes());
        hash.update([u8::from(target.is_some())]);
        if let Some(target) = target {
            hash.update((target.len() as u64).to_le_bytes());
            hash.update(target.as_bytes());
        }
    }
    let hex: String = hash.finalize()[..12].iter().map(|b| format!("{b:02x}")).collect();
    format!("names:{hex}")
}

#[cfg(test)]
#[path = "names_hash_tests.rs"]
mod names_hash_tests;
