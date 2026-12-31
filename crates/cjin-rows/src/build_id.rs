pub(crate) fn is_build_id(id: &str) -> bool {
    let (hex, length) = match id.strip_prefix("exe-") {
        Some(digest) => (digest, 24),
        None => (id, 12),
    };
    hex.len() == length && hex.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
#[path = "build_id_tests.rs"]
mod tests;
