use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) fn test_file_unread(
    top: &Path,
    file: &str,
    ids: &[String],
    runner: u32,
    parents: impl IntoIterator<Item = u32>,
    reads: &BTreeSet<PathBuf>,
) -> Option<String> {
    let path = top.join(file);
    if !parents.into_iter().any(|parent| parent == runner) || reads.contains(&path) {
        return None;
    }
    Some(format!(
        "{}: the tracer recorded no read of its test file {}, a tracer fault (inputs not known): results cover every tracked file",
        ids.join(", "), path.display()
    ))
}
