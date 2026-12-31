use super::origin::{Origin, ORIGIN};
use std::{fs, path::Path};

impl Origin {
    pub(super) fn read(folder: &Path) -> Option<Origin> {
        let text = fs::read_to_string(folder.join(ORIGIN)).ok()?;
        let mut lines = text.lines();
        let commit = lines.next()?;
        let top = lines.next()?;
        let target = lines.next()?;
        if commit.is_empty() || top.is_empty() || target.is_empty() || lines.next().is_some() {
            return None;
        }
        Some(Origin { commit: commit.into(), top: top.into(), target: target.into() })
    }
}
