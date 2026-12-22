use std::collections::BTreeSet;

pub(crate) fn parse_status(records: &[String], prefix: &str) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    let mut records = records.iter();
    while let Some(record) = records.next() {
        let path = match record.as_bytes().first() {
            Some(b'1') => record.splitn(9, ' ').nth(8),
            Some(b'u') => record.splitn(11, ' ').nth(10),
            Some(b'?') => record.get(2..),
            Some(b'2') => {
                if let Some(from) = records.next() {
                    insert(&mut paths, prefix, from);
                }
                record.splitn(10, ' ').nth(9)
            }
            _ => None,
        };
        if let Some(path) = path {
            insert(&mut paths, prefix, path);
        }
    }
    paths
}

fn insert(paths: &mut BTreeSet<String>, prefix: &str, path: &str) {
    if let Some(path) = path.strip_prefix(prefix).filter(|path| !path.is_empty()) {
        paths.insert(path.to_string());
    }
}
