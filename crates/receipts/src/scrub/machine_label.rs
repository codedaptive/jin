use crate::digest::sha256_hex;

/// How many hex digits of the host name's SHA-256 make the label: enough to tell a team's machines apart without
/// giving the name away.
const LABEL_DIGITS: usize = 12;

/// The machine a receipt names: the configured name, trimmed, when there is one; else the first 12 hex of the
/// SHA-256 of the host name.
pub fn machine_label(configured: Option<&str>, host_name: &str) -> String {
    match configured.map(str::trim) {
        Some(name) if !name.is_empty() => name.to_owned(),
        _ => sha256_hex(host_name.as_bytes())[..LABEL_DIGITS].to_owned(),
    }
}
