use cjin_report::{unreadable_line, Ran, UnreadableKind};
use cjin_rows::{CLAIM, LIST, STAT, UNREADABLE, WT};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn unreadable_lines(
    ran: &[Ran], test_files: &BTreeSet<String>, uncollected: &BTreeSet<String>,
    named: &mut BTreeSet<String>, keep: impl Fn(&str) -> bool,
) -> Vec<(String, String)> {
    let mut paths: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for run in ran {
        for row in run.rows.iter().filter(|row| {
            [WT, STAT, LIST, CLAIM].contains(&row.kind.as_str()) && row.hash.starts_with(UNREADABLE)
                && !named.contains(&row.name) && keep(&row.name)
        }) {
            paths.entry(&row.name).or_default().insert(run.case.id.clone());
        }
    }
    named.extend(paths.keys().map(|path| path.to_string()));
    let mut lines: Vec<_> = paths.iter().map(|(path, tests)| {
        let kind = match *path {
            file if uncollected.contains(file) => UnreadableKind::Uncollected,
            file if test_files.contains(file) => UnreadableKind::TestFile,
            _ => UnreadableKind::Product,
        };
        (path.to_string(), unreadable_line(&kind, path, tests))
    }).collect();
    for path in uncollected {
        if keep(path) && named.insert(path.clone()) {
            lines.push((path.clone(), unreadable_line(&UnreadableKind::Uncollected, path, &BTreeSet::new())));
        }
    }
    lines
}
