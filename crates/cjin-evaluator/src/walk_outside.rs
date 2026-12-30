use super::{lookup_key::lookup_key, once_each::once_each, reached::Reached, Evaluator};
use cjin_rows::OUT;
use read_regular::PathShape;
use std::collections::BTreeMap;
use std::path::Path;

fn links_on(path: &Path) -> usize {
    path.ancestors().filter(|p| p.symlink_metadata().is_ok_and(|m| m.is_symlink())).count()
}

fn rank(path: &Path) -> (usize, usize, String) {
    let name = path.to_string_lossy().into_owned();
    (links_on(path), name.len(), name)
}

impl Evaluator {
    pub(super) fn walk_outside(&self) {
        let mut outside_roots = Vec::new();
        let mut walks = BTreeMap::new();
        let mut candidates = Vec::new();
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        for entry in &self.entries {
            if read_regular::shape(entry) == PathShape::Directory {
                let linked = entry.symlink_metadata().is_ok_and(|m| m.is_symlink());
                let key = if linked { entry.clone() } else { lookup_key(entry).unwrap_or_else(|partial| partial) };
                groups.entry(key).or_default().push(entry);
            }
        }
        for names in groups.into_values() {
            let Some(((links, ..), winner)) = names.iter().map(|&name| (rank(name), name)).min() else {
                continue;
            };
            let (hash, mut files, roots) = self.outside_walk(winner);
            for file in &mut files {
                file.links += links;
            }
            candidates.extend(files);
            for name in names {
                outside_roots.extend(roots.iter().map(|(rel, target)| {
                    let logical = if rel.as_os_str().is_empty() { name.clone() } else { name.join(rel) };
                    (plain_path::plain(&logical), target.clone())
                }));
                walks.insert(name.clone(), hash.clone());
            }
        }
        for entry in self.entries.iter().filter(|entry| read_regular::shape(entry) != PathShape::Directory) {
            let key = lookup_key(entry).unwrap_or_else(|partial| partial);
            candidates.push(Reached { name: entry.clone(), links: links_on(entry), key });
        }
        *self.walks.lock().unwrap_or_else(|e| e.into_inner()) = walks;
        *self.outside_files.lock().unwrap_or_else(|e| e.into_inner()) = once_each(candidates);
        *self.outside_roots.lock().unwrap_or_else(|e| e.into_inner()) = outside_roots.into();
        for rows in self.cache.lock().unwrap_or_else(|e| e.into_inner()).values_mut() {
            rows.retain(|key, _| key.0 != OUT);
        }
    }
}
