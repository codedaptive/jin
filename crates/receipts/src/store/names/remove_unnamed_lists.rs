use std::fs;
use std::io;
use std::path::Path;

use super::unnamed_lists;

pub(in crate::store) fn remove_unnamed_lists(parent: &Path, check_id: &str) -> io::Result<usize> {
    let lists = unnamed_lists(parent, check_id);
    for path in &lists {
        fs::remove_file(path)?;
    }
    Ok(lists.len())
}
