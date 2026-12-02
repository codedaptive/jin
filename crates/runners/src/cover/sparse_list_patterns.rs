//! `sparse_list_patterns`: the patterns in the output of `jj sparse list`.

/// The patterns `listing` (the stdout of `jj sparse list`) holds, one per line, in its order. A trailing `\r` is
/// dropped from each line and empty lines are skipped, so an empty listing (nothing checked out) gives no patterns.
/// On Windows, `\` in a pattern becomes `/`, the separator `in_sparse_patterns` compares paths by. A line that is not
/// UTF-8 is an error naming it, since no path ccjin can name would match it.
pub(crate) fn sparse_list_patterns(listing: &[u8]) -> Result<Vec<String>, String> {
    listing
        .split(|byte| *byte == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .filter(|line| !line.is_empty())
        .map(|line| {
            let pattern = std::str::from_utf8(line).map_err(|_| {
                format!("jj sparse list printed a pattern that is not UTF-8: {}", String::from_utf8_lossy(line))
            })?;
            #[cfg(windows)]
            let pattern = pattern.replace('\\', "/");
            Ok(pattern.to_owned())
        })
        .collect()
}
