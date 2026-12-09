//! `repo_relative`: the paths a traced run read, as repository-relative paths.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The paths of `read` under the repository at `root`, relative to it with `/` between components. The tracer gives
/// each path as the process named it, which may pass through a link (macOS's `/var` is `/private/var`), so `root` is
/// compared through `canonical` whole and each path through `canonical` of its parent folder, with its last
/// component kept as named: a tracked link read through its own name keeps that name. A parent `canonical` gives
/// nothing for (a folder the run removed) is resolved through its nearest ancestor `canonical` gives, with the rest
/// appended. `root` is used as given when `canonical` gives nothing for it. A path outside the repository, the
/// repository's top itself and a path that is not UTF-8 are dropped.
pub(crate) fn repo_relative(
    read: &BTreeSet<PathBuf>,
    root: &Path,
    canonical: &dyn Fn(&Path) -> Option<PathBuf>,
) -> BTreeSet<String> {
    let root = canonical(root).unwrap_or_else(|| root.to_path_buf());
    read.iter()
        .filter_map(|path| {
            let resolved = resolved(path, canonical);
            let rest = resolved.strip_prefix(&root).ok()?;
            let parts = rest.iter().map(|part| part.to_str()).collect::<Option<Vec<_>>>()?;
            (!parts.is_empty()).then(|| parts.join("/"))
        })
        .collect()
}

/// `path` with its parent folder through `canonical` and its last component as named, so a final link is not
/// followed. The parent is its nearest ancestor that `canonical` gives with the remaining components appended, or as
/// given when none is; a path with no parent or no last component is as given.
fn resolved(path: &Path, canonical: &dyn Fn(&Path) -> Option<PathBuf>) -> PathBuf {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return path.to_path_buf();
    };
    parent
        .ancestors()
        .find_map(|ancestor| {
            let base = canonical(ancestor)?;
            Some(parent.strip_prefix(ancestor).map_or_else(|_| base.clone(), |rest| base.join(rest)))
        })
        .unwrap_or_else(|| parent.to_path_buf())
        .join(name)
}
