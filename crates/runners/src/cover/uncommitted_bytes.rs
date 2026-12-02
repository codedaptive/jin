//! `uncommitted_bytes`: the bytes a repository's changes not yet committed key as.

use super::untracked_path::UntrackedPath;

/// The tracked `diff` as it is, then each untracked path sorted by path: the path, a NUL, one kind byte, the
/// content's length (8 bytes, big-endian, as receipts' `entry_digest`) and the content. The kind byte is `f` for a
/// file, `x` for an executable file, `l` for a link (its target is the content) and `d` for a nested repository
/// (its commit, NUL and changes are the content): without it a link and a file holding the link's target would
/// give the same bytes, and a chmod on an untracked file would not show. A clean repository (no diff, no untracked
/// path) gives no bytes.
pub(crate) fn uncommitted_bytes(diff: &[u8], untracked: &[UntrackedPath]) -> Vec<u8> {
    let mut parts: Vec<(&str, u8, &[u8])> = untracked
        .iter()
        .map(|entry| match entry {
            UntrackedPath::File { path, executable: false, bytes } => (path.as_str(), b'f', bytes.as_slice()),
            UntrackedPath::File { path, executable: true, bytes } => (path.as_str(), b'x', bytes.as_slice()),
            UntrackedPath::Link { path, target } => (path.as_str(), b'l', target.as_slice()),
            UntrackedPath::Repository { path, content } => (path.as_str(), b'd', content.as_slice()),
        })
        .collect();
    parts.sort_by_key(|(path, _, _)| *path);
    let mut out = diff.to_vec();
    for (path, kind, content) in parts {
        out.extend_from_slice(path.as_bytes());
        out.push(0);
        out.push(kind);
        out.extend_from_slice(&u64::try_from(content.len()).unwrap_or(u64::MAX).to_be_bytes());
        out.extend_from_slice(content);
    }
    out
}
