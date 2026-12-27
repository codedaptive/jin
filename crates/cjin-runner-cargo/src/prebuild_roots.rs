use super::{fault_key::fault_key, home::Home, Cargo};
use std::collections::{BTreeMap, BTreeSet};

impl Cargo<'_> {
    pub(super) fn prebuild_roots(&self, roots: BTreeSet<String>, reason: &str, for_listing: bool) {
        let mut packages = BTreeMap::<_, Vec<String>>::new();
        let mut programs = BTreeMap::<_, Vec<_>>::new();
        for owner in roots {
            if self.builds.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&owner) {
                continue;
            }
            if for_listing {
                self.build_started.lock().unwrap_or_else(|e| e.into_inner())
                    .entry(owner.clone()).or_insert_with(std::time::Instant::now);
            }
            let error = match self.home_of(&owner) {
                Ok(Home::Root) => match (if self.store.read_only { Ok(()) } else { self.ask_versions(&owner, reason) })
                    .and_then(|()| self.workspace_of(&owner)) {
                    Ok(workspace) => {
                        packages.entry(workspace).or_default().push(owner);
                        continue;
                    }
                    Err(error) => error,
                },
                Ok(Home::Built { root, workspace, id }) => {
                    programs.entry((root, workspace)).or_default().push((owner, id));
                    continue;
                }
                Ok(Home::Unknown) => {
                    self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                        "{owner}: inputs not known: no listed Cargo workspace holds it; tests that start its programs cover every tracked file (rule 11.5)."
                    ));
                    self.outside.lock().unwrap_or_else(|e| e.into_inner()).insert(owner);
                    continue;
                }
                Err(error) => error,
            };
            self.builds.lock().unwrap_or_else(|e| e.into_inner()).insert(owner, Err(error));
        }
        for (workspace, wanted) in packages {
            if let Err(error) = self.build_workspace(&workspace, &wanted, reason, for_listing) {
                self.bound_faults.move_to(&fault_key(&workspace), &wanted);
                let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
                for root in wanted {
                    builds.insert(root, Err(error.clone()));
                }
            }
        }
        for ((root, workspace), owners) in programs {
            if let Err(error) = self.build_programs(&root, &workspace, &owners, reason) {
                let wanted: Vec<_> = owners.iter().map(|(owner, _)| owner.clone()).collect();
                self.bound_faults.move_to(&fault_key(&workspace), &wanted);
                let mut builds = self.builds.lock().unwrap_or_else(|e| e.into_inner());
                for (owner, _) in owners {
                    builds.insert(owner, Err(error.clone()));
                }
            }
        }
    }
}
