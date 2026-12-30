use std::collections::BTreeSet;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::time::Instant;

use crate::clean_run::CleanRun;
use crate::make_scratch_home::make_scratch_home;
use crate::measured::Measured;
use crate::outcome::Outcome;
use crate::read_kind::ReadKind;
use crate::remove_entry::remove_entry;
use crate::run_clean_watched::run_clean_watched;
use crate::run_report::RunReport;
use crate::run_spec::RunSpec;
use crate::trace::untraced::untraced;
use crate::trace::windows::collect_trace::collect_trace;
use crate::trace::windows::read_reports::read_reports;
use crate::trace::windows::watch_traced::watch_traced;
use crate::trace::windows::write_tracelib::write_tracelib;
use crate::traced_run::TracedRun;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;

pub(crate) fn run_traced_windows(spec: &RunSpec, clean: &CleanRun) -> Measured<TracedRun> {
    let start = Instant::now();
    let program = Path::new(&spec.cmd.program);
    let folder = match make_scratch_home() {
        Ok(folder) => folder,
        Err(fault) => {
            let start_failed = Some(Instant::now());
            let report = RunReport {
                outcome: Outcome::CouldNotStart {
                    reason: format!("could not make the scratch home: {}", fault.message),
                },
                wall: start.elapsed(),
                cpu: None,
                seen: None,
                limit_met: None,
                start_failed,
                ended_by_jin: false,
                tracer_fault: None,
                no_temp_folder: Some(fault),
            };
            return Measured {
                run: TracedRun {
                    report,
                    processes: Default::default(),
                    read: BTreeSet::new(),
                    unresolved: BTreeSet::new(),
                    removed: BTreeSet::new(),
                    renamed: Default::default(),
                    unresolved_removed: BTreeSet::new(),
                    unresolved_rename_from: BTreeSet::new(),
                    unresolved_rename_to: BTreeSet::new(),
                    kinds: Default::default(),
                    unseen: Vec::new(),
                },
                other_load: None,
            };
        }
    };
    let Ok(library) = write_tracelib(&folder) else {
        remove_entry(&folder, true);
        return untraced(spec, clean, None);
    };
    let library: Vec<u16> = library.as_os_str().encode_wide().chain([0]).collect();
    let mut root = None;
    let mut joined = Vec::new();
    let mut watch_unseen = Vec::new();
    let Measured { run: report, other_load } = run_clean_watched(spec, clean, |spec, child, start| {
        root = Some(child.id());
        watch_traced(spec, child, start, &library, &mut joined, &mut watch_unseen)
    });
    let reports = read_reports(&folder.join("reports"));
    remove_entry(&folder, true);
    let (mut read, unresolved, mut unseen, removed, renamed, unresolved_removed, unresolved_rename_from, unresolved_rename_to) =
        root.map(|pid| collect_trace(&reports, &joined, (pid, program))).unwrap_or_default();
    if root.is_none() {
        unseen.push(Unseen { program: program.to_path_buf(), why: UnseenWhy::NotInjected });
    }
    let mut processes = std::collections::BTreeMap::<u32, crate::process_reads::ProcessReads>::new();
    let mut kinds = std::collections::BTreeMap::<std::path::PathBuf, ReadKind>::new();
    for (pid, owner) in reports {
        for (child, image) in owner.children {
            processes.entry(child).or_default().parent = pid;
            kinds.entry(image.clone()).and_modify(|k| *k = (*k).max(ReadKind::Open)).or_insert(ReadKind::Open);
            read.insert(image);
        }
        for (path, kind) in &owner.read {
            kinds.entry(path.clone()).and_modify(|k| *k = (*k).max(*kind)).or_insert(*kind);
        }
        let process = processes.entry(pid).or_default();
        process.image = owner.image.unwrap_or_default();
        process.paths = owner.read;
        process.unresolved = owner.unresolved;
        process.removed = owner.removed;
        process.renamed = owner.renamed;
        process.unresolved_removed = owner.unresolved_removed;
        process.unresolved_rename_from = owner.unresolved_rename_from;
        process.unresolved_rename_to = owner.unresolved_rename_to;
        process.named = owner.named;
        if Some(pid) == root {
            process.parent = std::process::id();
        }
    }
    unseen.extend(watch_unseen);
    Measured {
        run: TracedRun {
            report, processes, read, kinds, unresolved, unseen, removed, renamed,
            unresolved_removed, unresolved_rename_from, unresolved_rename_to,
        },
        other_load,
    }
}
