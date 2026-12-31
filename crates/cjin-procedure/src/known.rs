use crate::cases::id_path;
use crate::listed_as;
use crate::prove::Run;
use crate::scope::within;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Known {
    Test,
    Product,
    NoTest,
}

impl Run<'_> {
    pub(crate) fn known(&self, files: &BTreeSet<String>, include_ignored: bool) -> Result<BTreeMap<String, Known>, cjin_runner::RunFault> {
        let mut out = BTreeMap::new();
        let mut stored: BTreeMap<String, Vec<cjin_store::StoredInventory>> = BTreeMap::new();
        let mut placed: BTreeMap<String, String> = BTreeMap::new();
        let mut covered: BTreeSet<String> = BTreeSet::new();
        let current = |row: &cjin_rows::Row| self.world.rows.current(row);
        for runner in &self.world.config.runners {
            let kind = self.world.runners.runner(&runner.kind);
            for root in &runner.roots {
                for file in files.iter().filter(|f| within(std::slice::from_ref(&root.path), f)) {
                    let folder = cjin_rows::written_name(file.rsplit_once('/').map_or("", |(folder, _)| folder));
                    for path in cjin_cases::folders_between(&root.path, file) {
                        let source = cjin_cases::source_key(&runner.name, &path);
                        if !stored.contains_key(&source) {
                            let mut listings = self.world.store.inventories_of(&source).map_err(|e| format!("4:{e}"))?;
                            listings.retain(|inventory| inventory.failure.is_none());
                            stored.insert(source.clone(), listings);
                        }
                        let found = &stored[&source];
                        if found.is_empty() {
                            continue;
                        }
                        if found.iter().flat_map(|i| &i.rows).any(|row| {
                            (row.kind == cjin_rows::WT && row.name == *file || row.kind == cjin_rows::LIST && row.name == folder) && !cjin_rows::never_equal(&row.hash) && current(row) == row.hash
                        }) {
                            covered.insert(file.clone());
                        }
                        let mut said = out.get(file).copied().unwrap_or(Known::NoTest);
                        for id in found.iter().flat_map(|i| i.tests.iter().chain(i.ignored.iter().filter(|_| include_ignored))) {
                            let Some(case) = TestCase::parse(id, runner) else { continue };
                            if !within(&[id_path(&case)], file) {
                                continue;
                            }
                            if !placed.contains_key(id) {
                                placed.insert(id.clone(), kind.file_of(&case)?);
                            }
                            if placed[id] != *file {
                                continue;
                            }
                            if said != Known::Test {
                                said = listed_as(&case, file, kind);
                            }
                        }
                        out.insert(file.clone(), said);
                    }
                }
            }
        }
        out.retain(|file, said| *said != Known::NoTest || covered.contains(file));
        Ok(out)
    }
}
