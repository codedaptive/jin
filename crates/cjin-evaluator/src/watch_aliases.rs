use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

#[derive(Clone, Default)]
pub struct WatchAliases(Arc<RwLock<Snapshot>>);

#[derive(Default)]
struct Snapshot {
    by_target: BTreeMap<PathBuf, BTreeSet<PathBuf>>,
    links: BTreeSet<PathBuf>,
}

impl WatchAliases {
    pub(super) fn publish(&self, pairs: Vec<(PathBuf, PathBuf)>, keep_going: &dyn Fn() -> bool) -> Vec<PathBuf> {
        let mut snapshot = Snapshot::default();
        let mut roots = Vec::new();
        for (name, target) in pairs {
            if !keep_going() {
                return Vec::new();
            }
            if !snapshot.by_target.contains_key(&target) {
                roots.push(target.clone());
            }
            let names = snapshot.by_target.entry(target.clone()).or_default();
            if name != target {
                snapshot.links.insert(name.clone());
                names.insert(name);
            }
        }
        *self.0.write().unwrap_or_else(|e| e.into_inner()) = snapshot;
        roots
    }

    pub(super) fn names(&self, path: PathBuf) -> Vec<PathBuf> {
        let snapshot = self.0.read().unwrap_or_else(|e| e.into_inner());
        let mut result = vec![path];
        if snapshot.links.is_empty() {
            return result;
        }
        let path = result[0].clone();
        for target in path.ancestors() {
            let Some(names) = snapshot.by_target.get(target) else { continue };
            let Ok(suffix) = path.strip_prefix(target) else { continue };
            for name in names {
                let alias = if suffix.as_os_str().is_empty() { name.clone() } else { name.join(suffix) };
                let shadowed = alias.ancestors().take_while(|dir| *dir != name.as_path()).skip(1)
                    .any(|dir| snapshot.links.contains(dir));
                if !shadowed && !result.contains(&alias) {
                    result.push(alias);
                }
            }
        }
        result
    }
}
