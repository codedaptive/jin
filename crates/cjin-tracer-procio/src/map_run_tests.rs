use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::map_run::map_run;

#[test]
fn map_run_keeps_run_and_process_removes_and_renames() {
    let paths = |values: &[&str]| values.iter().map(PathBuf::from).collect::<BTreeSet<_>>();
    let moves = |values: &[(&str, &str)]| values.iter()
        .map(|(to, from)| (PathBuf::from(to), PathBuf::from(from))).collect::<BTreeMap<_, _>>();
    let deadline = Instant::now();
    let seen = deadline + Duration::from_secs(1);
    for(label, removed, renamed, unresolved_removed, unresolved_from, unresolved_to) in [
        ("remove", paths(&["/w/gone"]), moves(&[]), paths(&["/w/gone"]), paths(&[]), paths(&[])),
        ("rename", paths(&[]), moves(&[("/w/after", "/w/before")]),
            paths(&[]), paths(&["/w/before"]), paths(&["/w/after"])),
    ] {
        let mut run = procio::TracedRun {
            report: procio::RunReport {
                outcome: procio::Outcome::Exited { code: 0 }, ended_by_jin: false,
                wall: Duration::ZERO, cpu: None, seen: Some(seen), limit_met: Some(deadline), start_failed: None,
                tracer_fault: None, no_temp_folder: None,
            },
            processes: Default::default(),
            read: Default::default(),
            kinds: [
                (PathBuf::from("/w/partial-create"), procio::ReadKind::Create),
                (PathBuf::from("/w/resolved-create"), procio::ReadKind::Create),
                (PathBuf::from("/w/partial-write"), procio::ReadKind::Write),
            ].into(),
            unresolved: paths(&["/w/partial-create", "/w/partial-write", "/w/failed-read"]),
            removed: removed.clone(), renamed: renamed.clone(), unseen: vec![],
            unresolved_removed: unresolved_removed.clone(),
            unresolved_rename_from: unresolved_from.clone(),
            unresolved_rename_to: unresolved_to.clone(),
            #[cfg(target_os = "macos")]
            tool_copies: Default::default(),
        };
        let first = run.processes.entry(1).or_default();
        first.removed = removed.clone();
        first.renamed = renamed.clone();
        first.unresolved_removed = unresolved_removed.clone();
        first.unresolved_rename_from = unresolved_from.clone();
        first.unresolved_rename_to = unresolved_to.clone();
        run.processes.entry(2).or_default();
        let outcome = cjin_tracer::Traced { over_limit: Some(deadline), ..Default::default() };
        let traced = map_run(run, outcome);
        assert_eq!(traced.over_limit, Some(deadline), "{label}");
        assert_eq!(traced.seen, Some(seen), "{label}");
        assert_eq!(traced.removed, removed, "{label}");
        assert_eq!(traced.renamed, renamed, "{label}");
        assert_eq!(traced.processes[&1].removed, removed, "{label}");
        assert_eq!(traced.processes[&1].renamed, renamed, "{label}");
        assert!(traced.processes[&2].removed.is_empty(), "{label}");
        assert!(traced.processes[&2].renamed.is_empty(), "{label}");
        assert_eq!(traced.unresolved_removed, unresolved_removed, "{label}");
        assert_eq!(traced.unresolved_rename_from, unresolved_from, "{label}");
        assert_eq!(traced.unresolved_rename_to, unresolved_to, "{label}");
        assert_eq!(traced.processes[&1].unresolved_removed, unresolved_removed, "{label}");
        assert_eq!(traced.processes[&1].unresolved_rename_from, unresolved_from, "{label}");
        assert_eq!(traced.processes[&1].unresolved_rename_to, unresolved_to, "{label}");
        assert!(traced.processes[&2].unresolved_removed.is_empty(), "{label}");
        assert!(traced.processes[&2].unresolved_rename_from.is_empty(), "{label}");
        assert!(traced.processes[&2].unresolved_rename_to.is_empty(), "{label}");
        assert!(traced.reads.is_empty(), "{label}");
        assert_eq!(traced.created, paths(&["/w/partial-create", "/w/resolved-create"]), "{label}");
        assert_eq!(traced.unresolved_created, paths(&["/w/partial-create"]), "{label}");
        assert_eq!(traced.unresolved, paths(&["/w/partial-create", "/w/partial-write", "/w/failed-read"]), "{label}");
        assert!(traced.processes[&1].paths.is_empty(), "{label}");
        assert!(traced.processes[&1].unresolved.is_empty(), "{label}");
    }
}
