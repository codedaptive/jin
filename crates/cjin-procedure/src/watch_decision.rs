use cjin_report::Ran;
use cjin_rows::{WatchJudge, WatchJudgment, WatchReport};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct WatchDecision {
    pub told: bool,
    pub lost: bool,
    pub changed: BTreeMap<String, String>,
}

impl WatchDecision {
    pub fn judge(watcher: &dyn WatchJudge, ran: &[Ran], reports: &[WatchReport]) -> Self {
        let mut groups: BTreeMap<&str, Vec<&Ran>> = BTreeMap::new();
        for run in ran {
            if let Some(id) = run.staged_run.as_deref() {
                groups.entry(id).or_default().push(run);
            }
        }
        let mut decision = Self {
            lost: reports.iter().any(|report| matches!(report, WatchReport::Lost { .. })),
            ..Self::default()
        };
        for id in ran.iter().filter_map(|run| run.staged_run.as_deref()) {
            let Some(group) = groups.remove(id) else { continue };
            match judge_group(watcher, &group, reports) {
                WatchJudgment::Kept => {}
                WatchJudgment::Lost => decision.lost = true,
                WatchJudgment::Changed(path) => {
                    decision.changed.insert(id.to_owned(), path.display().to_string());
                }
            }
        }
        decision
    }

    pub fn withdraw(&self, id: &str) -> bool {
        self.told || self.lost || self.changed.contains_key(id)
    }
}

fn judge_group(watcher: &dyn WatchJudge, group: &[&Ran], reports: &[WatchReport]) -> WatchJudgment {
    let first = group[0];
    let start = (first.started, first.started_monotonic);
    if group.len() == 1 {
        return watcher.judge(start, &first.reads, &first.evidence, reports);
    }
    let mut evidence = first.evidence.clone();
    for run in &group[1..] {
        evidence.created.extend(run.evidence.created.iter().cloned());
        evidence.removed.extend(run.evidence.removed.iter().cloned());
        evidence.renamed.extend(run.evidence.renamed.clone());
        evidence.unresolved.extend(run.evidence.unresolved.iter().cloned());
    }
    let mut reads: Vec<_> = group.iter().flat_map(|run| run.reads.iter().cloned()).collect();
    reads.sort_unstable();
    reads.dedup();
    watcher.judge(start, &reads, &evidence, reports)
}
