use crate::{Row, LIST, OUT, STAT, UNREADABLE_NAMES, WT};
use std::path::Path;

pub fn watch_touches(top: &Path, path: &Path, reads: &[Row]) -> bool {
    reads.iter().any(|row| {
        let read = top.join(&row.name);
        match row.kind.as_str() {
            WT | STAT => path == read,
            LIST => path.parent() == Some(read.as_path()),
            OUT if row.hash.starts_with("names:") || row.hash.starts_with(UNREADABLE_NAMES) => path.starts_with(read),
            OUT => path == read,
            _ => false,
        }
    })
}
