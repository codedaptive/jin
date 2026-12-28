use crate::cases::Listed;
use std::collections::BTreeMap;

pub(crate) fn first_file_per_id<'a>(listed: impl IntoIterator<Item = &'a Listed>) -> BTreeMap<&'a str, &'a str> {
    let mut files = BTreeMap::new();
    for entry in listed {
        files.entry(entry.case.id.as_str()).or_insert(entry.file.as_str());
    }
    files
}
