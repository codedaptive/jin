use super::init_listed::Unplaced;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn listed_files(
    cases: Vec<TestCase>, known: &BTreeSet<String>, file_of: &dyn Fn(&TestCase) -> Option<Result<(String, bool), RunFault>>,
    holder_of: &dyn Fn(&TestCase) -> Option<String>,
) -> Result<(BTreeSet<String>, Unplaced, BTreeMap<String, BTreeSet<String>>), RunFault> {
    let mut files = BTreeSet::new();
    let mut unplaced = Unplaced::new();
    let mut held = BTreeMap::<String, BTreeSet<String>>::new();
    for case in cases {
        if matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "doc") {
            continue;
        }
        let Some(placed) = file_of(&case) else { continue };
        let (file, module) = placed?;
        if matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "unit" || kind == "bin") && !known.contains(&file) && !module {
            continue;
        }
        if file.ends_with('/') {
            unplaced.entry(file.clone()).or_default().push((case.id.clone(), holder_of(&case)));
        }
        held.entry(file.clone()).or_default().insert(case.id);
        files.insert(file);
    }
    Ok((files, unplaced, held))
}
