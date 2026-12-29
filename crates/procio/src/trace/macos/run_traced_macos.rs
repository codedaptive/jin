use std::ffi::{OsStr, OsString};
use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Once;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::find_program::{find_program, seen};
use crate::is_executable::is_executable;
use crate::kept_env::kept_env;
use crate::run_clean_watched::run_clean_watched;
use crate::watch_run::watch_run;
use crate::trace::macos::parse_report::parse_report;
use crate::trace::macos::protect_hardened::protect_hardened;
use crate::trace::macos::report_record::ReportRecord;
use crate::trace::macos::system_protects::system_protects;
use crate::trace::macos::trace_env::{trace_env, INTACT, LIBRARY, REPORTS};
use crate::trace::macos::traced_result::traced_result;
use crate::trace::macos::tracer_library::TRACER_LIBRARY;
use crate::trace::untraced::untraced;
use crate::{own_start, remove_entry, sweep_temp, CleanRun, Measured, Outcome, RunSpec, TracedRun, Unseen, UnseenWhy};

static NEXT_TRACE: AtomicU64 = AtomicU64::new(0);
static SWEPT: Once = Once::new();

pub(crate) fn run_traced_macos(spec: &RunSpec, clean: &CleanRun) -> Measured<TracedRun> {
    let folder = match make_trace_folder() {
        Ok(folder) => folder,
        Err(error) => return untraced(spec, clean, Some(format!("could not make the trace folder: {error}"))),
    };
    let reports = folder.join(REPORTS);
    let mut traced = spec.clone();
    let kept = clean.keep_env.as_ref().map(|keep| kept_env(keep, std::env::vars_os(), false));
    let value = |name| seen(name, &spec.cmd, kept.as_deref(), &[], &|key| std::env::var_os(key), false);
    let existing = value("DYLD_INSERT_LIBRARIES");
    let requested = std::env::var_os("JIN_TRACE_DIR").is_some()
        && !value("JIN_TOOLS").is_some_and(|path| !path.is_empty());
    traced.cmd.env.extend(trace_env(&folder.join(LIBRARY), &reports, existing.as_deref()));
    let since = SystemTime::now();
    let Measured { run: report, other_load } = run_clean_watched(&traced, clean, |spec, child, start| {
        let detached = || {
            let (records, ..) = read_reports(&reports, false);
            super::detached::detached(&reports, &records, since)
        };
        watch_run(spec, child, start, &detached)
    });
    let root = match report.outcome {
        Outcome::NotInstalled | Outcome::CouldNotStart { .. } => None,
        _ => Some(root_program(spec, kept.as_deref())),
    };
    let (records, complete, unknown_base) = read_reports(&reports, requested);
    let (mut read, mut kinds, unresolved, mut unseen) = traced_result(&records, std::process::id(), root.as_deref());
    for record in records.iter().flat_map(|(_, events)| events) {
        if let ReportRecord::Start { exe, ppid } = record {
            if *ppid != std::process::id() && exe.is_absolute() {
                read.insert(exe.clone());
                kinds.entry(exe.clone()).and_modify(|k| *k = (*k).max(crate::ReadKind::Open)).or_insert(crate::ReadKind::Open);
            }
        }
    }
    let processes = super::process_reads::processes(&records);
    let tool_copies = super::copies::copies(records, &mut unseen);
    unseen = protect_hardened(unseen, system_protects);
    if let Some(program) = root {
        if !complete {
            unseen.push(Unseen { program: program.clone(), why: UnseenWhy::ReadLost });
        }
        if unknown_base {
            unseen.push(Unseen { program, why: UnseenWhy::UnknownBase });
        }
    }
    remove_entry(&folder, true);
    let run = TracedRun {
        removed: processes.values().flat_map(|p| &p.removed).cloned().collect(),
        renamed: processes.values().flat_map(|p| &p.renamed).map(|(to, from)| (to.clone(), from.clone())).collect(),
        unresolved_removed: processes.values().flat_map(|p| &p.unresolved_removed).cloned().collect(),
        unresolved_rename_from: processes.values().flat_map(|p| &p.unresolved_rename_from).cloned().collect(),
        unresolved_rename_to: processes.values().flat_map(|p| &p.unresolved_rename_to).cloned().collect(),
        report, processes, read, kinds, unresolved, unseen, tool_copies,
    };
    Measured { run, other_load }
}

fn make_trace_folder() -> io::Result<PathBuf> {
    let parent = std::env::temp_dir();
    SWEPT.call_once(|| sweep_temp(&parent, "jin-trace-", 4));
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let count = NEXT_TRACE.fetch_add(1, Ordering::Relaxed);
    let folder = parent.join(format!("jin-trace-{}-{}-{nanos}-{count}", std::process::id(), own_start()));
    let mut builder = DirBuilder::new();
    builder.mode(0o700);
    builder.create(&folder)?;
    let filled = builder
        .create(folder.join(REPORTS))
        .and_then(|()| fs::write(folder.join(REPORTS).join(INTACT), []))
        .and_then(|()| fs::write(folder.join(LIBRARY), TRACER_LIBRARY));
    if let Err(error) = filled {
        remove_entry(&folder, true);
        return Err(error);
    }
    Ok(folder)
}

/// The run's own program as the spawn found it: a path joined to `cmd.cwd` (or the current folder) when relative,
/// a bare name searched on the PATH the run sees. One not found is the name as given.
fn root_program(spec: &RunSpec, kept: Option<&[(OsString, OsString)]>) -> PathBuf {
    match find_program(&spec.cmd, kept, &[], |name: &OsStr| std::env::var_os(name), is_executable, false)
    {
        Some(found) => std::path::absolute(&found).unwrap_or(found),
        None => PathBuf::from(&spec.cmd.program),
    }
}

fn read_reports(reports: &Path, requested: bool) -> (Vec<(u32, Vec<ReportRecord>)>, bool, bool) {
    let Ok(entries) = fs::read_dir(reports) else { return (Vec::new(), false, false) };
    let mut found = Vec::new();
    let mut unknown_base = false;
    use std::os::unix::fs::MetadataExt;
    let mut complete = reports.join(INTACT).is_file() && reports.parent().and_then(|dir| fs::read_dir(dir).ok())
        .is_some_and(|mut entries| entries.all(|entry| entry.is_ok_and(|e| {
            !e.file_name().as_encoded_bytes().starts_with(b"starting-") || e.metadata().is_ok_and(|m| m.nlink() > 1)
        })));
    for entry in entries {
        let Ok(entry) = entry else {
            complete = false;
            continue;
        };
        if entry.file_name() == INTACT {
            continue;
        }
        let pid = entry.file_name().to_str().and_then(|name| name.parse().ok());
        let (Some(pid), Ok(bytes)) = (pid, fs::read(entry.path())) else {
            complete = false;
            continue;
        };
        let (records, whole, unknown) = parse_report(&bytes, requested);
        complete &= whole && matches!(records.first(), Some(ReportRecord::Start { .. }));
        unknown_base |= unknown;
        found.push((pid, records));
    }
    found.sort_by_key(|(pid, _)| *pid);
    (found, complete, unknown_base)
}
