use std::fs::DirEntry;

pub(super) fn reserved(entry: &DirEntry) -> bool {
    entry.file_name() == cjin_runner::FILLING
}
