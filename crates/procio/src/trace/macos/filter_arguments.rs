use super::{report_record::ReportRecord, resolve_read::resolve_read};
use crate::{under_protected_folder, ReadKind, Unseen, UnseenWhy};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

#[derive(Default)]
struct Rustdoc {
    owners: BTreeSet<u32>,
    parents: BTreeMap<u32, BTreeSet<u32>>,
    traced: BTreeSet<u32>,
    opaque: BTreeSet<u32>,
    created: BTreeSet<PathBuf>,
}

impl Rustdoc {
    fn started_by_rustdoc(&self, owner: u32) -> bool {
        let mut seen = BTreeSet::new();
        let mut next: Vec<u32> = self.parents_of(owner).collect();
        while let Some(pid) = next.pop() {
            if self.owners.contains(&pid) {
                return true;
            }
            let passes = self.traced.contains(&pid) && !self.opaque.contains(&pid);
            if passes && seen.insert(pid) {
                next.extend(self.parents_of(pid));
            }
        }
        false
    }

    fn parents_of(&self, pid: u32) -> impl Iterator<Item = u32> + '_ {
        self.parents.get(&pid).into_iter().flatten().copied()
    }

    fn parent_of(&mut self, child: u32, parent: u32) {
        self.parents.entry(child).or_default().insert(parent);
    }
}

fn origins(reports: &[(u32, Vec<ReportRecord>)]) -> Rustdoc {
    let mut doc = Rustdoc::default();
    for (owner, records) in reports {
        let mut rustdoc = false;
        for record in records {
            match record {
                ReportRecord::Start { exe, ppid } => {
                    doc.parent_of(*owner, *ppid);
                    doc.traced.insert(*owner);
                    if under_protected_folder(exe) {
                        doc.opaque.insert(*owner);
                    }
                    rustdoc = exe.file_name().is_some_and(|name| name == "rustdoc");
                    if rustdoc {
                        doc.owners.insert(*owner);
                    }
                }
                ReportRecord::ArgumentsOnly => {
                    doc.opaque.insert(*owner);
                }
                ReportRecord::Exec { pid, .. } => doc.parent_of(*pid, *owner),
                ReportRecord::Read { base, path, kind: ReadKind::Create } if rustdoc => {
                    doc.created.insert(resolve_read(base, path));
                }
                _ => {}
            }
        }
    }
    doc
}

fn made_by_rustdoc(image: &Path, created: &BTreeSet<PathBuf>) -> bool {
    image.is_absolute()
        && !image.components().any(|part| part == Component::ParentDir)
        && image.ancestors().any(|path| created.contains(path))
}

pub(super) fn filter_arguments(reports: &mut [(u32, Vec<ReportRecord>)]) -> Vec<Unseen> {
    let doc = origins(reports);
    let mut unknown = BTreeSet::new();
    for (owner, records) in reports {
        let mut image = PathBuf::new();
        let from_doc = doc.started_by_rustdoc(*owner);
        let mut drop_reads = false;
        records.retain(|record| {
            match record {
                ReportRecord::Start { exe, .. } => {
                    image.clone_from(exe);
                    drop_reads = false;
                }
                ReportRecord::ArgumentsOnly => {
                    drop_reads = !made_by_rustdoc(&image, &doc.created);
                    if drop_reads && from_doc && !under_protected_folder(&image) {
                        unknown.insert(image.clone());
                    }
                }
                ReportRecord::Read { .. } | ReportRecord::Named { .. } => return !drop_reads,
                _ => {}
            }
            true
        });
    }
    unknown.into_iter().map(|program| Unseen { program, why: UnseenWhy::OriginUnknown }).collect()
}
