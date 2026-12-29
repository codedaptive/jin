use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use crate::procio_in::map_run;

#[test]
fn map_run_keeps_run_and_process_removes_and_renames() {
    let paths = |values: &[&str]| values.iter().map(PathBuf::from).collect::<BTreeSet<_>>();
    let moves = |values: &[(&str, &str)]| values.iter()
        .map(|(to, from)| (PathBuf::from(to), PathBuf::from(from))).collect::<BTreeMap<_, _>>();
    for (label, removed, renamed) in [
        ("remove", paths(&["/w/gone"]), moves(&[])),
        ("rename", paths(&[]), moves(&[("/w/after", "/w/before")])),
    ] {
        let mut run = procio::TracedRun {
            report: procio::RunReport {
                outcome: procio::Outcome::Exited { code: 0 }, ended_by_jin: false,
                wall: Duration::ZERO, cpu: None, seen: None, start_failed: None,
                tracer_fault: None, no_temp_folder: None,
            },
            processes: Default::default(),
            read: Default::default(), kinds: Default::default(), unresolved: Default::default(),
            removed: removed.clone(), renamed: renamed.clone(), unseen: vec![],
            #[cfg(target_os = "macos")]
            tool_copies: Default::default(),
        };
        let first = run.processes.entry(1).or_default();
        first.removed = removed.clone();
        first.renamed = renamed.clone();
        run.processes.entry(2).or_default();
        let traced = map_run(run, Default::default());
        assert_eq!(traced.removed, removed, "{label}");
        assert_eq!(traced.renamed, renamed, "{label}");
        assert_eq!(traced.processes[&1].removed, removed, "{label}");
        assert_eq!(traced.processes[&1].renamed, renamed, "{label}");
        assert!(traced.processes[&2].removed.is_empty(), "{label}");
        assert!(traced.processes[&2].renamed.is_empty(), "{label}");
        assert!(traced.reads.is_empty(), "{label}");
        assert!(traced.unresolved.is_empty(), "{label}");
        assert!(traced.processes[&1].paths.is_empty(), "{label}");
        assert!(traced.processes[&1].unresolved.is_empty(), "{label}");
    }
}
