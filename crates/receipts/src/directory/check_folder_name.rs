use crate::digest::sha256_hex;

/// A kept name is at most this long, and a hashed one too: far under every filesystem's limit on one name.
const MAX_NAME: usize = 64;
/// The readable part of a hashed name; with `-` and the hash it stays within `MAX_NAME`.
const MAX_PREFIX: usize = 40;
const HASH_DIGITS: usize = 16;
/// The device names without a digit that Windows refuses for a file or folder whatever follows the first dot;
/// `com` and `lpt` with one digit are checked in `is_device_name`.
const DEVICE_NAMES: [&str; 4] = ["con", "prn", "aux", "nul"];

/// The name of `check_id`'s folder under `validation/tensile/` and `.tensile/receipts/`, hashed or not, the same on
/// every platform and for every run.
///
/// An id is kept as it is when it is already a safe name, so the folders of short ids (`unit`, `demo`) are named
/// after them: 1 to 64 bytes of `[a-z0-9._-]` (lowercase only, so two names never collide on a case-insensitive
/// filesystem), not starting or ending with `.` (Windows drops a trailing dot; a leading one hides the folder), the
/// part before the first `.` not a Windows device name, and not ending in `-` followed by 16 lowercase hex digits (the
/// hashed form, so a kept name never equals another id's hashed name).
///
/// Any other id is named `<prefix>-<hash>`: the hash is the first 16 hex digits of the SHA-256 of the id, so two
/// ids give two names but for a 64-bit collision; the prefix keeps the id readable, lowercased with every other
/// character `-` (dots included, so a hashed name is never a device name), runs of `-` made one, none first, cut to
/// 40 bytes, none last, `check` when nothing is left.
pub fn check_folder_name(check_id: &str) -> String {
    if is_kept(check_id) {
        return check_id.to_owned();
    }
    let hash = sha256_hex(check_id.as_bytes());
    format!("{}-{}", prefix(check_id), &hash[..HASH_DIGITS])
}

fn is_kept(id: &str) -> bool {
    let bytes = id.as_bytes();
    let stem = id.split('.').next().unwrap_or(id);
    (1..=MAX_NAME).contains(&bytes.len())
        && bytes.iter().all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-'))
        && !id.starts_with('.')
        && !id.ends_with('.')
        && !is_device_name(stem)
        && !looks_hashed(bytes)
}

fn is_device_name(stem: &str) -> bool {
    if DEVICE_NAMES.contains(&stem) {
        return true;
    }
    let bytes = stem.as_bytes();
    bytes.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt")) && bytes[3].is_ascii_digit()
}

fn looks_hashed(bytes: &[u8]) -> bool {
    let Some(dash) = bytes.len().checked_sub(HASH_DIGITS + 1) else {
        return false;
    };
    bytes[dash] == b'-' && bytes[dash + 1..].iter().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn prefix(id: &str) -> String {
    let mut out = String::new();
    for c in id.chars().map(|c| c.to_ascii_lowercase()) {
        let c = if matches!(c, 'a'..='z' | '0'..='9' | '_') { c } else { '-' };
        if !(c == '-' && (out.is_empty() || out.ends_with('-'))) {
            out.push(c);
        }
    }
    out.truncate(MAX_PREFIX);
    let trimmed = out.trim_end_matches('-');
    if trimmed.is_empty() { "check".to_owned() } else { trimmed.to_owned() }
}
