use super::{mark, FileTime, SavedRun, Store, TestCase, Versions, WriteGate};
use cjin_rows::WatchMode;
use cjin_runner::BuildRecords;
use cjin_store::{RunSettlement, StagedRun, UnsettledBuildReads, UnsettledBuildWrites, UnsettledRun};
use std::collections::{BTreeMap, HashMap};
use std::time::{Instant, SystemTime};

struct Group<'a> {
    end: Option<(SystemTime, Instant)>,
    runner: &'a str,
    root: String,
    tools: Option<Vec<(String, String)>>,
    indices: Vec<usize>,
    runs: Vec<SavedRun<'a>>,
    files: BTreeMap<&'a str, i64>,
    builds: Vec<&'a BuildRecords>,
}

pub(super) fn save_made_with<'a>(
    db: &dyn Store,
    settlement: &dyn RunSettlement,
    watch: WatchMode,
    runs: impl ExactSizeIterator<Item = (&'a TestCase, SavedRun<'a>, Option<(&'a str, i64)>, SystemTime, Instant, &'a BuildRecords)>,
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
    for (index, (case, run, measured, ended_at, ended_monotonic, build)) in runs.enumerate() {
        let (root, tools) = versions(case);
        let runner = case.runner.as_str();
        let end = staged.then_some((ended_at, ended_monotonic));
        let position = *positions.entry((end.map(|(_, monotonic)| monotonic), runner, root.clone())).or_insert_with(|| {
            groups.push(Group {
                end, runner, root, tools: tools.clone(), indices: Vec::new(), runs: Vec::new(), files: BTreeMap::new(), builds: Vec::new(),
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
        group.builds.push(build);
    }
    if staged { groups.sort_by_key(|group| group.end.map(|(_, monotonic)| monotonic)); }
    for Group { end, runner, root, tools, indices, runs, files, builds } in groups {
        let source = cjin_cases::source_key(runner, &root);
        let files: Vec<_> = files.into_iter()
            .map(|(file, duration_ms)| FileTime { source: &source, file, duration_ms })
            .collect();
        let tools = tools.as_deref().unwrap_or_default();
        let result = match end {
            Some((ended_at, ended_monotonic)) => stage_group(settlement, UnsettledRun {
                runs: &runs, ended_at, ended_monotonic, runner, root: &root, tools, files: &files, replaced: &[], kept: &[],
                build_reads: &[], build_writes: &[],
            }, &builds, (latch, permit)).map(|staged| {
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

fn stage_group(settlement: &dyn RunSettlement, batch: UnsettledRun<'_>, builds: &[&BuildRecords], gate: WriteGate<'_>)
    -> Result<StagedRun, ()> {
    let reads: Vec<_> = builds.iter().flat_map(|build| &build.reads)
        .map(|(unit, artifact, rows)| UnsettledBuildReads { unit, artifact, rows }).collect();
    let writes: Vec<_> = builds.iter().flat_map(|build| &build.writes)
        .map(|(unit, files)| UnsettledBuildWrites { unit, files }).collect();
    stage(settlement, UnsettledRun { build_reads: &reads, build_writes: &writes, ..batch }, gate)
}

fn stage(settlement: &dyn RunSettlement, batch: UnsettledRun<'_>, (latch, permit): WriteGate<'_>) -> Result<StagedRun, ()> {
    if !latch.can_write(permit) { return Err(()); }
    settlement.save_runs_unsettled(batch)
        .map_err(|error| mark(latch, permit, "save_runs_unsettled", error))
}

#[cfg(test)]
#[path = "save_made_with_tests.rs"]
mod tests;
