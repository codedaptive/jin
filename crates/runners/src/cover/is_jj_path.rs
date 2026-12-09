//! `is_jj_path`: whether an entry is jj's own, by any `.jj` component of its path, judged below the repository root
//! for an entry under it.

use std::path::{Component, Path};

use super::is_jj_name::is_jj_name;

/// Whether the entry at `full` is `.jj` or under one, judged from the paths alone, without reading the disk. Both
/// paths are normalized lexically (`normalize`). When normalized `full` starts with every component of normalized
/// `root`, only the components after `root` are checked, so a repository that itself sits under a `.jj` component
/// does not make its own entries jj's; otherwise every component of `full` is checked, so an entry outside the root
/// is jj's only when its own path passes through a `.jj`. Normalizing makes `ws/.jj/../x` the entry `ws/x`.
pub(crate) fn is_jj_path(full: &Path, root: &Path) -> bool {
    let full = normalize(full);
    let root = normalize(root);
    let below = if full.starts_with(&root) { &full[root.len()..] } else { &full[..] };
    below.iter().any(|component| match component {
        Component::Normal(name) => name.to_str().is_some_and(is_jj_name),
        _ => false,
    })
}

/// The components of `path` with each `.` dropped and each `..` taking away the name before it; a `..` with no name
/// before it, a root and a prefix are kept.
fn normalize(path: &Path) -> Vec<Component<'_>> {
    let mut kept = Vec::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir if matches!(kept.last(), Some(Component::Normal(_))) => {
                kept.pop();
            }
            other => kept.push(other),
        }
    }
    kept
}
