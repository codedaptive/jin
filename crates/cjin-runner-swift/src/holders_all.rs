use crate::{holders, owner_and_name, Swift, Target};
use cjin_cases::{TestCase, TestKind};
use std::collections::{BTreeMap, BTreeSet};

impl Swift<'_> {
    pub(crate) fn holders_all(&self, cases: &[&TestCase]) -> Vec<Option<Vec<String>>> {
        let mut groups = BTreeMap::new();
        let cached = self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner());
        for case in cases {
            if cached.contains_key(&case.id) {
                continue;
            }
            let TestKind::Swift { node } = &case.kind else { continue };
            let (folder, id) = node.split_once("::").unwrap_or((node, node));
            let key = (case.runner.as_str(), folder.trim_end_matches('/'));
            groups.entry(key).or_insert_with(Vec::new).push((case.id.as_str(), id));
        }
        drop(cached);
        for ((runner, folder), requests) in groups {
            let Some(runner) = self.ctx.config.runner(runner) else { continue };
            let Ok(package) = self.package(runner, folder) else { continue };
            let Some(target) = package.targets.iter().find(|t| t.test && t.folder == folder) else { continue };
            self.resolve_holders(&package.root, target, requests);
        }
        let cached = self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner());
        cases.iter().map(|case| cached.get(&case.id).cloned()).collect()
    }

    fn include_siblings(&self, root: &str, target: &Target, misses: &mut BTreeMap<String, String>) {
        let siblings = holders::load(self.ctx.state, root, None);
        let marker = format!(":{}/::", target.folder);
        let cached = self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner());
        for key in siblings.into_keys() {
            if !key.contains(&marker) || cached.contains_key(&key) {
                continue;
            }
            let Some((_, id)) = key.split_once("::") else { continue };
            if let Some((_, name)) = owner_and_name(&target.module, id) {
                misses.entry(key).or_insert(name);
            }
        }
    }

    fn resolve_holders(&self, root: &str, target: &Target, requests: Vec<(&str, &str)>) {
        let sources: Vec<_> = target.files.iter()
            .filter(|f| target.declares(f) && f.ends_with(".swift")).cloned().collect();
        let saved = holders::load(self.ctx.state, root, Some(&self.manifest_hash(root)));
        let top = self.ctx.evaluator.top();
        let mut misses = BTreeMap::new();
        for (key, id) in requests {
            let kept: Vec<_> = saved.get(key).into_iter().flatten()
                .filter(|f| sources.contains(*f) && top.join(f).is_file()).cloned().collect();
            if !kept.is_empty() {
                self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).insert(key.into(), kept);
            } else if let Some((_, name)) = owner_and_name(&target.module, id) {
                misses.insert(key.to_owned(), name);
            }
        }
        if self.planning || misses.is_empty() {
            return;
        }
        let Some(ting) = self.ting else { return };
        self.include_siblings(root, target, &mut misses);
        let names: Vec<_> = misses.values().collect::<BTreeSet<_>>().into_iter().cloned().collect();
        let Ok(found) = ting.declared_all(&names, &target.folder) else { return };
        let mut cached = self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner());
        for (key, name) in misses {
            let named: Vec<_> = sources.iter().filter(|file| {
                found.get(&name).into_iter().flatten().any(|d| &d.path == *file)
            }).cloned().collect();
            cached.insert(key, if named.is_empty() { sources.clone() } else { named });
        }
    }
}
