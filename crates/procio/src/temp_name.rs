pub(crate) fn temp_name(name: &str, prefix: &str, fields: usize) -> Option<(u32, u128)> {
    let found: Vec<&str> = name.strip_prefix(prefix)?.split('-').collect();
    let digits = |field: &&str| !field.is_empty() && field.bytes().all(|b| b.is_ascii_digit());
    if found.len() != fields || !found.iter().all(digits) {
        return None;
    }
    let [pid, start, ..] = found.as_slice() else { return None };
    Some((pid.parse().ok()?, start.parse().ok()?))
}
