use super::dep_gap::DepGap;
use std::path::Path;

pub(super) fn dep_gap_note(gap: &DepGap, info: &Path, what: &str, target_dir: &Path) -> String {
    let gap = match gap {
        DepGap::Absent(_) => format!("{}: the dep-info Cargo wrote for {what} is gone", info.display()),
        DepGap::Unreadable(reason) => reason.clone(),
    };
    format!("{gap}, so what it was built from is unknown. Prove again when no other cargo is building in {}.", target_dir.display())
}
