//! `status_paths`: the path bytes of each entry `git status --porcelain=v1 -z --no-renames` prints.

/// Each NUL-ended entry `XY <path>` (the last may lack its NUL) gives its bytes after the three of `XY `, raw and in
/// the order printed, repeats kept; an entry of three bytes or fewer gives nothing. `--no-renames` means no second
/// path follows an entry. The fork's `statusPaths` (4fdda779 src/extensions/host/fresh/checkpoint.ts:135-146).
pub(crate) fn status_paths(status: &[u8]) -> Vec<Vec<u8>> {
    status.split(|&byte| byte == 0).filter(|entry| entry.len() > 3).map(|entry| entry[3..].to_vec()).collect()
}
