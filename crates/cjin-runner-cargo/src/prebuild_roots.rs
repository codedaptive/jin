use super::{home::Home, workspace_meta::workspace_of, Cargo};
use std::collections::{BTreeMap, BTreeSet};

impl Cargo<'_> {
    pub(super) fn prebuild_roots(&self, roots: BTreeSet<String>, reason: &str) {
        let mut packages = BTreeMap::<_, Vec<String>>::new();
        let mut programs = BTreeMap::<_, Vec<_>>::new();
        for owner in roots {
            if self.builds.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&owner) {
                continue;
            }
            match self.home_of(&owner) {
                Ok(Home::Root) => packages.entry(workspace_of(self, &owner)).or_default().push(owner),
                Ok(Home::Built { root, workspace, id }) => programs.entry((root, workspace)).or_default().push((owner, id)),
                Ok(Home::Unknown) => {
                    self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                        "{owner}: inputs not known: no listed Cargo workspace holds it; tests that start its programs cover every tracked file (rule 11.5)."
                    ));
                    self.outside.lock().unwrap_or_else(|e| e.into_inner()).insert(owner);
                }
                Err(error) => {
                    self.builds.lock().unwrap_or_else(|e| e.into_inner()).insert(owner, Err(error));
                }
            }
        }
        for (workspace, wanted) in packages {
            if let Err(error) = self.build_workspace(&workspace, &wanted, reason) {
                let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
                for root in wanted {
                    builds.insert(root, Err(error.clone()));
                }
            }
        }
        for ((root, workspace), owners) in programs {
            if let Err(error) = self.build_programs(&root, &workspace, &owners, reason) {
                let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
                for (owner, _) in owners {
                    builds.insert(owner, Err(error.clone()));
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "prebuild_roots_tests.rs"]
mod tests;
