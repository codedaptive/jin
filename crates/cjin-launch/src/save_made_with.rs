use super::{mark, FileTime, SavedRun, Store, TestCase, Versions, WriteGate};
use cjin_rows::WatchMode;
use cjin_store::{RunSettlement, StagedRun, UnsettledRun};
use std::collections::{BTreeMap, HashMap};
use std::time::SystemTime;

struct Group<'a> {
    ended_at: Option<SystemTime>,
    runner: &'a str,
    root: String,
    tools: Option<Vec<(String, String)>>,
    indices: Vec<usize>,
    runs: Vec<SavedRun<'a>>,
    files: BTreeMap<&'a str, i64>,
}

pub(super) fn save_made_with<'a>(
    db: &dyn Store,
    settlement: &dyn RunSettlement,
    watch: WatchMode,
    runs: impl ExactSizeIterator<Item = (&'a TestCase, SavedRun<'a>, Option<(&'a str, i64)>, SystemTime)>,
    (latch, permit): WriteGate<'_>,
    versions: &Versions<'_>,
) -> (Vec<String>, Vec<Option<String>>, Vec<StagedRun>) {
    let mut linked = Vec::new();
    let mut ids = vec![String::new(); runs.len()];
    let mut staged_ids = vec![None; runs.len()];
    let mut positions = HashMap::new();
    let mut groups = Vec::new();
    let staged = match watch {
        WatchMode::Off | WatchMode::Legacy => false,
        WatchMode::Files | WatchMode::Directories => true,
    };
    for (index, (case, run, measured, end)) in runs.enumerate() {
        let (root, tools) = versions(case);
        let runner = case.runner.as_str();
        let ended_at = staged.then_some(end);
        let position = *positions.entry((ended_at, runner, root.clone())).or_insert_with(|| {
            groups.push(Group {
                ended_at, runner, root, tools: tools.clone(), indices: Vec::new(), runs: Vec::new(), files: BTreeMap::new(),
            });
            groups.len() - 1
        });
        let group = &mut groups[position];
        if group.tools != tools {
            group.tools = None;
        }
        group.indices.push(index);
        group.runs.push(run);
        group.files.extend(measured);
    }
    if staged { groups.sort_by_key(|group| group.ended_at); }
    for Group { ended_at, runner, root, tools, indices, runs, files } in groups {
        let source = cjin_cases::source_key(runner, &root);
        let files: Vec<_> = files.into_iter()
            .map(|(file, duration_ms)| FileTime { source: &source, file, duration_ms })
            .collect();
        let tools = tools.as_deref().unwrap_or_default();
        let result = match ended_at {
            Some(ended_at) => stage(settlement, UnsettledRun {
                runs: &runs, ended_at, runner, root: &root, tools, files: &files, replaced: &[], kept: &[],
                build_reads: &[], build_writes: &[],
            }, (latch, permit)).map(|staged| {
                indices.iter().for_each(|&index| staged_ids[index] = Some(staged.id.clone()));
                let saved = staged.result_ids.clone();
                linked.push(staged);
                saved
            }),
            None => db.save_runs_made_with(&runs, runner, &root, tools, &files)
                .map_err(|error| mark(latch, permit, "save_runs_made_with", error)),
        };
        let Ok(saved) = result else { break };
        for (index, id) in indices.into_iter().zip(saved) {
            ids[index] = id;
        }
    }
    (ids, staged_ids, linked)
}

fn stage(settlement: &dyn RunSettlement, batch: UnsettledRun<'_>, (latch, permit): WriteGate<'_>) -> Result<StagedRun, ()> {
    if !latch.can_write(permit) { return Err(()); }
    settlement.save_runs_unsettled(batch)
        .map_err(|error| mark(latch, permit, "save_runs_unsettled", error))
}

#[cfg(test)]
#[path = "save_made_with_tests.rs"]
mod tests;
