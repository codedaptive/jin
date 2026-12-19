use std::fs::DirEntry;

pub(super) const RESERVED: &[&str] = &[".cjin-lock", ".cjin-holder", ".cjin-folder"];

pub(super) fn reserved(entry: &DirEntry) -> bool {
    let name = entry.file_name();
    name == cjin_runner::FILLING || RESERVED.iter().any(|&kept| name == kept)
}
