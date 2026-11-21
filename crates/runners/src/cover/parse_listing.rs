//! `parse_listing`: the paths in `git ls-files -z` output.

/// The NUL-separated paths in `stdout`, sorted, each once: empty pieces are dropped, and a path git lists more than
/// once (an unmerged path appears once per stage) is kept once. A path that is not UTF-8 is an error naming it.
pub(crate) fn parse_listing(stdout: &[u8]) -> Result<Vec<String>, String> {
    let mut paths = stdout
        .split(|byte| *byte == 0)
        .filter(|piece| !piece.is_empty())
        .map(|piece| {
            String::from_utf8(piece.to_vec())
                .map_err(|_| format!("the path {} is not UTF-8", String::from_utf8_lossy(piece)))
        })
        .collect::<Result<Vec<String>, String>>()?;
    paths.sort();
    paths.dedup();
    Ok(paths)
}
