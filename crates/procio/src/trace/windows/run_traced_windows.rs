//! `run_traced_windows`: `run_traced` on Windows, a clean run with the tracer's library loaded into its program and
//! the processes the program starts through a hooked call.
//!
//! No sibling unit tests: it starts a real program and makes and removes real folders, which a unit test may not.
//! Its pure parts (`parse_report`, `resolve_against`, `collect_trace`) have their own; it is proved on Windows by
//! `tests/trace_windows.rs`.

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use crate::clean_run::CleanRun;
use crate::make_scratch_home::make_scratch_home;
use crate::remove_scratch_home::remove_scratch_home;
use crate::run_clean_watched::run_clean_watched;
use crate::run_spec::RunSpec;
use crate::trace::untraced::untraced;
use crate::trace::windows::collect_trace::collect_trace;
use crate::trace::windows::read_reports::read_reports;
use crate::trace::windows::watch_traced::watch_traced;
use crate::trace::windows::write_tracelib::write_tracelib;
use crate::traced_run::TracedRun;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;

/// Makes a trace folder of its own (`make_scratch_home`, whatever `clean.scratch_home` says) and writes the library
/// and its reports folder there (`write_tracelib`); when either fails, what was made is removed and the run runs
/// untraced (`untraced`), its program named as `TracerCannotStart`. Otherwise runs `spec` as `run_clean` does,
/// watched by `watch_traced`, then reads the reports before the trace folder is removed. `read` is every path the reports
/// hold; `unseen` is each process of the run with no report (`collect_trace`), then what `watch_traced` could not
/// watch. A program that never started is one `Unseen` naming it as `NotInjected`. A trace folder that cannot be
/// removed is named in one line on stderr and the answer is still returned.
pub(crate) fn run_traced_windows(spec: &RunSpec, clean: &CleanRun) -> TracedRun {
    let program = Path::new(&spec.cmd.program);
    let Ok(folder) = make_scratch_home() else {
        return untraced(spec, clean);
    };
    let Ok(library) = write_tracelib(&folder) else {
        remove(&folder);
        return untraced(spec, clean);
    };
    let library: Vec<u16> = library.as_os_str().encode_wide().chain([0]).collect();
    let mut root = None;
    let mut joined = Vec::new();
    let mut watch_unseen = Vec::new();
    let report = run_clean_watched(spec, clean, |spec, child, start| {
        root = Some(child.id());
        watch_traced(spec, child, start, &library, &mut joined, &mut watch_unseen)
    });
    let reports = read_reports(&folder.join("reports"));
    remove(&folder);
    let (read, mut unseen) = match root {
        Some(pid) => collect_trace(&reports, &joined, (pid, program)),
        None => (BTreeSet::new(), vec![Unseen { program: program.to_path_buf(), why: UnseenWhy::NotInjected }]),
    };
    unseen.extend(watch_unseen);
    TracedRun { report, read, unseen }
}

/// Removes the trace folder; a failure is one line on stderr.
fn remove(folder: &Path) {
    if let Err(error) = remove_scratch_home(folder) {
        // Not `eprintln!`: it panics when stderr is closed, and the answer must still be returned.
        let _ = writeln!(io::stderr(), "could not remove the trace folder {}: {error}", folder.display());
    }
}
