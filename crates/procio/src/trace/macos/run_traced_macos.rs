//! `run_traced_macos`: a clean run with the tracer library loaded into every process it starts.
//!
//! No sibling unit tests: it starts a real program and makes and removes real folders. Its pure parts
//! (`trace_env`, `parse_report`, `traced_result`) have their own; it is proved by the ZIT `tests/trace_macos.rs`.

use std::ffi::{OsStr, OsString};
use std::fs::{self, DirBuilder};
use std::io::{self, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::clean_run::CleanRun;
use crate::find_program::find_program;
use crate::is_executable::is_executable;
use crate::kept_env::kept_env;
use crate::measured::Measured;
use crate::outcome::Outcome;
use crate::remove_scratch_home::remove_scratch_home;
use crate::run_clean_watched::run_clean_watched;
use crate::trace::macos::parse_report::parse_report;
use crate::trace::macos::report_record::ReportRecord;
use crate::trace::macos::trace_env::trace_env;
use crate::trace::macos::traced_result::traced_result;
use crate::trace::macos::tracer_library::TRACER_LIBRARY;
use crate::trace::untraced::untraced;
use crate::traced_run::TracedRun;
use crate::watch_run::watch_run;
use crate::RunSpec;

const INSERT: &str = "DYLD_INSERT_LIBRARIES";

static NEXT_TRACE: AtomicU64 = AtomicU64::new(0);

pub(crate) fn run_traced_macos(spec: &RunSpec, clean: &CleanRun) -> Measured<TracedRun> {
    let Ok(folder) = make_trace_folder() else { return untraced(spec, clean) };
    let reports = folder.join("reports");
    let mut traced = spec.clone();
    let existing = existing_insert(spec, clean);
    traced.cmd.env.extend(trace_env(&folder.join("libjintrace.dylib"), &reports, existing.as_deref()));
    let mut pid = None;
    let Measured { run: report, other_load } = run_clean_watched(&traced, clean, |spec, child, start| {
        pid = Some(child.id());
        watch_run(spec, child, start)
    });
    let root = match report.outcome {
        Outcome::NotInstalled | Outcome::CouldNotStart { .. } => None,
        _ => Some(root_program(spec, clean)),
    };
    let mut records = read_reports(&reports);
    if records.is_empty() {
        if let Some(pid) = pid {
            records = super::nested_reports::nested_reports(pid);
        }
    }
    let (read, kinds, unseen) = traced_result(&records, std::process::id(), root.as_deref());
    if let Err(error) = remove_scratch_home(&folder) {
        let _ = writeln!(io::stderr(), "could not remove the trace folder {}: {error}", folder.display());
    }
    Measured { run: TracedRun { report, read, kinds, unseen }, other_load }
}

/// Makes `jin-trace-<pid>-<nanos>-<counter>` under the system temp folder, its `reports` folder (both mode 0700,
/// made with `create` so an existing folder is never reused) and the library in it. On a failure what was made is
/// removed.
fn make_trace_folder() -> io::Result<PathBuf> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let name = format!("jin-trace-{}-{nanos}-{}", std::process::id(), NEXT_TRACE.fetch_add(1, Ordering::Relaxed));
    let folder = std::env::temp_dir().join(name);
    let mut builder = DirBuilder::new();
    builder.mode(0o700);
    builder.create(&folder)?;
    let filled = builder.create(folder.join("reports")).and_then(|()| fs::write(folder.join("libjintrace.dylib"), TRACER_LIBRARY));
    if let Err(error) = filled {
        let _ = remove_scratch_home(&folder);
        return Err(error);
    }
    Ok(folder)
}

/// The `DYLD_INSERT_LIBRARIES` the run would get without the tracer, in `command_for`'s order: the last pair in
/// `cmd.env`; else none when `cmd.env_remove` names it; else the inherited value, when `clean` keeps it.
fn existing_insert(spec: &RunSpec, clean: &CleanRun) -> Option<OsString> {
    if let Some((_, value)) = spec.cmd.env.iter().rev().find(|(name, _)| name == INSERT) {
        return Some(value.clone());
    }
    if spec.cmd.env_remove.iter().any(|name| name == INSERT) {
        return None;
    }
    match &clean.keep_env {
        Some(keep) if !keep.iter().any(|name| name == INSERT) => None,
        _ => std::env::var_os(INSERT),
    }
}

/// The run's own program as the spawn found it: a path joined to `cmd.cwd` (or the current folder) when relative,
/// a bare name searched on the PATH the run sees. One not found is the name as given.
fn root_program(spec: &RunSpec, clean: &CleanRun) -> PathBuf {
    let kept = clean.keep_env.as_ref().map(|keep| kept_env(keep, std::env::vars_os(), false));
    match find_program(&spec.cmd, kept.as_deref(), &[], |name: &OsStr| std::env::var_os(name), is_executable, false) {
        Some(found) => std::path::absolute(&found).unwrap_or(found),
        None => PathBuf::from(&spec.cmd.program),
    }
}

/// Each report file in `reports` whose name is a pid, with its records, in pid order. A folder or file that cannot
/// be read gives nothing for it: what it held was not seen, and `traced_result` names the programs that wrote none.
pub(super) fn read_reports(reports: &Path) -> Vec<(u32, Vec<ReportRecord>)> {
    let Ok(entries) = fs::read_dir(reports) else { return Vec::new() };
    let mut found: Vec<(u32, Vec<ReportRecord>)> = entries
        .flatten()
        .filter_map(|entry| {
            let pid = entry.file_name().to_str()?.parse().ok()?;
            fs::read(entry.path()).ok().map(|bytes| (pid, parse_report(&bytes)))
        })
        .collect();
    found.sort_by_key(|(pid, _)| *pid);
    found
}
