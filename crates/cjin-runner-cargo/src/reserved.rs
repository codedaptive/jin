use super::reserved_names::RESERVED_NAMES;
use std::fs::DirEntry;

pub(super) fn reserved(entry: &DirEntry) -> bool {
    let name = entry.file_name();
    name == cjin_runner::FILLING || RESERVED_NAMES.iter().any(|&kept| name == kept)
}
