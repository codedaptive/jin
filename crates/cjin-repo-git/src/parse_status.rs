use std::collections::BTreeSet;

pub(crate) fn parse_status(stdout: &[u8]) -> BTreeSet<String> {
    String::from_utf8_lossy(stdout)
        .split('\0')
        .filter_map(|entry| match entry.as_bytes().first() {
            Some(b'1') => entry.splitn(9, ' ').nth(8),
            Some(b'u') => entry.splitn(11, ' ').nth(10),
            _ => None,
        })
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect()
}
