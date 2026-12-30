use crate::watch_decision::WatchDecision;
use cjin_report::Report;
use cjin_runner::Unkept;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn apply_watch_decision(
    report: &mut Report, decision: &WatchDecision, settled: bool,
) -> BTreeSet<usize> {
    let mut withdrawn = BTreeSet::new();
    let mut affected = BTreeMap::new();
    for (index, run) in report.ran.iter_mut().enumerate() {
        let Some(id) = run.staged_run.take() else { continue };
        let spoiled = decision.withdraw(&id);
        if !settled || spoiled {
            run.result_id.clear();
        }
        if !spoiled || decision.told {
            continue;
        }
        withdrawn.insert(index);
        let (_, names) = affected.entry(id).or_insert_with(|| (index, Vec::new()));
        names.push(run.case.id.clone());
        names.extend(run.tests_left.iter().cloned());
    }
    if decision.lost || !withdrawn.is_empty() {
        name_changes(report, decision, &withdrawn, affected);
    }
    withdrawn
}

fn name_changes(
    report: &mut Report, decision: &WatchDecision, withdrawn: &BTreeSet<usize>, affected: BTreeMap<String, (usize, Vec<String>)>,
) {
    let mut pending: BTreeSet<_> = report.pending.iter().map(|(case, _)| case.id.clone()).collect();
    for &index in withdrawn {
        let run = &report.ran[index];
        if pending.insert(run.case.id.clone()) {
            report.pending.push((run.case.clone(), run.why.clone()));
        }
    }
    report.remaining = report.pending.len();
    if decision.lost {
        pending.extend(affected.into_values().flat_map(|(_, names)| names));
        let tests: Vec<_> = pending.into_iter().collect();
        let line = Unkept::Lost.message(cjin_rows::Ran::Test { id: "", tests_left: &tests });
        report.unkept_line = Some(line.clone());
        report.add_finding(line);
        return;
    }
    let mut ordered: Vec<_> = affected.into_iter().collect();
    ordered.sort_unstable_by_key(|(_, (index, _))| *index);
    for (stage, (index, mut names)) in ordered {
        let id = &report.ran[index].case.id;
        let mut seen = BTreeSet::new();
        names.retain(|name| seen.insert(name.clone()));
        let line = Unkept::Changed(decision.changed[&stage].clone()).message(cjin_rows::Ran::Test { id, tests_left: &names });
        report.keep_first_unkept_line(&line);
        report.add_finding(line);
    }
}
