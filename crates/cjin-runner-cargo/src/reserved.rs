use std::fs::DirEntry;

pub(super) fn reserved(entry: &DirEntry) -> bool {
    matches!(entry.file_name().to_str(), Some(".cjin-lock" | ".cjin-holder" | ".cjin-folder" | cjin_runner::FILLING))
}
