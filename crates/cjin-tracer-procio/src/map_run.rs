use crate::kinds;
use cjin_tracer::Traced;
use procio::ReadKind;
use std::collections::BTreeSet;

pub(crate) fn map_run(run: procio::TracedRun, outcome: Traced) -> Traced {
    let unseen = run.unseen.iter().map(|u| {
        crate::unseen_entry::unseen_entry(u, run.report.tracer_fault.as_ref().map(|(_, text)| text.as_str()))
    }).collect();
    #[cfg(target_os = "macos")]
    let programs = run.tool_copies.into_iter().filter_map(|(path, copy)| {
        copy.ok().map(|hash| (path, hash))
    }).collect();
    #[cfg(not(target_os = "macos"))]
    let programs = Default::default();
    let mut named = std::collections::BTreeMap::<_, BTreeSet<_>>::new();
    for process in run.processes.values().filter(|p| p.parent == std::process::id()) {
        for (name, paths) in &process.named {
            named.entry(name.clone()).or_default().extend(paths.iter().cloned());
        }
    }
    let created: BTreeSet<_> = run.kinds.iter().filter(|(_, kind)| **kind == ReadKind::Create)
        .map(|(path, _)| path.clone()).collect();
    Traced {
        named, programs,
        wall: run.report.wall,
        seen: run.report.seen,
        ended_by_jin: run.report.ended_by_jin,
        reads: run.read,
        unresolved_created: created.intersection(&run.unresolved).cloned().collect(),
        created,
        writes: run.kinds.iter().filter(|(_, kind)| **kind >= ReadKind::Write).map(|(path, _)| path.clone()).collect(),
        kinds: kinds::kinds(run.kinds),
        unresolved: run.unresolved,
        removed: run.removed,
        renamed: run.renamed,
        unresolved_removed: run.unresolved_removed,
        unresolved_rename_from: run.unresolved_rename_from,
        unresolved_rename_to: run.unresolved_rename_to,
        processes: run.processes.into_iter().map(|(pid, p)| (pid, cjin_tracer::Process {
            writes: p.paths.iter().filter(|(_, kind)| **kind >= ReadKind::Write).map(|(path, _)| path.clone()).collect(),
            parent: p.parent, image: p.image, paths: kinds::kinds(p.paths), unresolved: p.unresolved,
            removed: p.removed, renamed: p.renamed,
            unresolved_removed: p.unresolved_removed,
            unresolved_rename_from: p.unresolved_rename_from,
            unresolved_rename_to: p.unresolved_rename_to,
        })).collect(),
        unseen,
        ..outcome
    }
}
