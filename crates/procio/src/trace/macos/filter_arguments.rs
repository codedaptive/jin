use super::{report_record::ReportRecord, resolve_read::resolve_read};
use crate::{under_protected_folder, ReadKind, Unseen, UnseenWhy};
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

#[derive(Default)]
struct Rustdoc {
    owners: BTreeSet<u32>,
    children: BTreeSet<u32>,
    created: BTreeSet<PathBuf>,
}

fn origins(reports: &[(u32, Vec<ReportRecord>)]) -> Rustdoc {
    let mut doc = Rustdoc::default();
    for (owner, records) in reports {
        let mut rustdoc = false;
        for record in records {
            match record {
                ReportRecord::Start { exe, .. } => {
                    rustdoc = exe.file_name().is_some_and(|name| name == "rustdoc");
                    if rustdoc {
                        doc.owners.insert(*owner);
                    }
                }
                ReportRecord::Exec { pid, .. } if rustdoc => {
                    doc.children.insert(*pid);
                }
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
        let mut from_doc = false;
        let mut drop_reads = false;
        records.retain(|record| {
            match record {
                ReportRecord::Start { exe, ppid } => {
                    image.clone_from(exe);
                    from_doc = doc.owners.contains(ppid) || doc.children.contains(owner);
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
