//! `parse_staged_entries`: `git ls-files -z -s -t` output as (path, is gitlink, is skip-worktree) triples.

/// Each `<tag> <mode> <object> <stage>\t<path>` entry of NUL-separated `ls-files -s -t` output as its path, whether
/// it is a gitlink (the mode after the tag is `160000`, a nested repository's commit pointer, not a file; the fork's
/// `isGitlinkEntry`, 4fdda779 src/extraction/index.ts:1346-1349) and whether it is skip-worktree (tag `S`: git lists
/// the path without looking for it on disk). Entries without a tab are skipped. With `-z` paths are unquoted, so
/// non-ASCII names survive verbatim.
pub(crate) fn parse_staged_entries(output: &str) -> Vec<(String, bool, bool)> {
    output
        .split('\0')
        .filter_map(|entry| {
            let tab = entry.find('\t')?;
            Some((entry[tab + 1..].to_string(), entry.get(2..8) == Some("160000"), entry.starts_with('S')))
        })
        .collect()
}
