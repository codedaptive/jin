//! `ReportRecord`: one record of a tracer report file, and the format the tracer library writes.
//!
//! The library (`tracelib/macos/`) writes one file per process, `<reports>/<pid>` with the pid in decimal. A file
//! is records back to back; each is one kind byte, then a fixed number of fields, each field ending in a NUL byte:
//! - `S`, 2 fields: the parent's pid (decimal) and the process's own executable path. Written when the file is
//!   opened, so a file starts with one; a process that execs into another traced image appends another.
//! - `R` (open), `W` (open for writing), `C` (exclusive creation), `T` (probe) and `L` (list), 2 fields: base and path. The base is empty when the path is absolute; else the current folder, or the
//!   folder of an `*at` call's descriptor.
//! - `X`, 3 fields: the pid that will run the program, the program as passed, and its base (as for `R`).
//! - `Y`, 4 fields: the pid, the tool copy, the base for either relative path, and the requested program or script.
//! - `D`, 4 fields: the pid, why preparing or starting the copy failed, the base and the original.
//! - `N`, 1 field: a spawned pid whose start had not appeared when its parent resumed.
//! - `F`, no fields: the `execve` just recorded did not happen.
//!
//! A record cut short at the end of a file makes the trace incomplete.

use std::path::PathBuf;

/// One record of a report file (see the module doc for the bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReportRecord {
    /// `S`: the library started in this process.
    Start {
        ppid: u32,
        exe: PathBuf,
    },
    /// `R`: a path read, listed or asked about.
    Read { base: PathBuf, path: PathBuf, kind: crate::ReadKind },
    /// `B`: an additional named-thread attribution for a read.
    Named { thread: String, base: PathBuf, path: PathBuf },
    /// `X`: process `pid` is about to run `program`.
    Exec { pid: u32, program: PathBuf, base: PathBuf },
    /// A hardened program and the signed image that ran, or why Jin could not make it.
    Tool { pid: u32, original: PathBuf, copy: Result<PathBuf, String> },
    /// A substitution seen by a run without tools. The copy's start cannot vouch for the requested path.
    Protected(PathBuf),
    /// The parent returned from spawn before this child announced itself.
    NoStart(u32),
    /// `F`: the last `Exec` of this process (an `execve`) failed.
    ExecFailed,
}

/// Reject a replacement during the run. A later registration must describe
/// the installed bytes that supplied the image, even across several launches.
#[cfg(target_os = "macos")]
pub(super) fn copies(
    reports: Vec<(u32, Vec<ReportRecord>)>,
    unseen: &mut Vec<crate::Unseen>,
) -> std::collections::BTreeMap<PathBuf, Result<String, String>> {
    let mut tools = std::collections::BTreeMap::new();
    for event in reports.into_iter().flat_map(|(_, records)| records) {
        let ReportRecord::Tool { original, copy, .. } = event else {
            continue;
        };
        let prior = tools.entry(original).or_insert_with(|| copy.clone());
        if prior.is_ok() && prior != &copy {
            *prior = Err(copy.err().unwrap_or_else(|| "the program changed during the run".into()));
        }
    }
    tools.into_iter().map(|(program, copy)| {
        let result = copy.and_then(|image| {
            let hash = std::fs::read(&program).and_then(|bytes| super::tool_image::content_hash(&bytes));
            match hash {
                Ok(key) if image.parent().is_some_and(|dir| dir.ends_with(&key)) => Ok(key),
                _ => Err("the installed program changed during the run".into()),
            }
        });
        if result.is_err() && !unseen.iter().any(|u| u.program == program) {
            unseen.push(crate::Unseen { program: program.clone(), why: crate::UnseenWhy::Protected });
        }
        (program, result)
    }).collect()
}
