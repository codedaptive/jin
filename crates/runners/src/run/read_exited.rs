//! `read_exited`: the reader's outcome for a run that exited, from what it left on disk.
//!
//! No sibling unit tests: it reads real files, which a unit test may not. Its decisions are `exited_verdict`'s,
//! `cannot_execute`'s and `broken_line`'s, each with its own tests; it is proved by `tests/run_check`.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Seek};
use std::path::{Path, PathBuf};

use checks::Check;
use receipts::{Outcome, Verdict};

use super::broken_line::broken_line;
use super::cannot_execute::cannot_execute;
use super::counted_reader::counted_reader;
use super::exited_verdict::exited_verdict;
use super::inside_repo::inside_repo;
use super::reader::Reader;
use super::repo_roots::repo_roots;
use super::run_cargo_home::run_cargo_home;
use crate::junit::read_as_text;
use crate::text::RunLog;
use crate::TestEntry;

/// The reader's outcome and entries for a run that exited with `code`, from the log and, for JUnit, the results
/// file at `results`, and that file's path when it was read; a `command` check's entries are those its
/// `counted_reader` reads from the log, none when it has none. The reader is given the cargo home an ordinary run uses
/// (`run_cargo_home`: the check's own, else the inherited one, else the home's `.cargo`; none when no home is set).
/// The log is read line by line (`RunLog::file`), never held whole. A log that cannot be opened, or whose read fails
/// partway through any pass, is `broken`. A results file that is not there is given to the reader as
/// `the run wrote no results file at <check.results>`; one that
/// cannot otherwise be opened or read through as UTF-8 text as
/// `could not read the results file <check.results>: <error>`, each naming the check's declared results path; the
/// path of neither is given back. A run that exited 126 or 127, or with a non-zero exit whose log has cargo's
/// could-not-execute line, gets `cannot_execute`'s outcome in place of the reader's, given `program` (the program the
/// run started), a program being the repository's when, taken from `cwd` (the folder the run started in), it is under
/// `root` (the top folder of the tree the run happened in) or its resolved form, since cargo names paths as its own
/// resolved folder gives them (`/private/var` for `/var` on macOS). A run that printed a line that says it broke
/// (`broken_line`: the runner's phrases, the check's `broken_when` or a full-disk line; for go, not a module lookup
/// `module_absent` reads as the code's fault) keeps the reader's outcome whatever its exit. A log that cannot be read
/// stays `broken` whatever either says. On Windows each entry's place has each `\` turned into `/` (`place_slashes`),
/// first run and rerun alike, since `rerun_failed` reads its rerun through `read_exited`.
#[allow(clippy::too_many_arguments)] // the run's own parts, as `run_check_with` and `rerun_failed` hold them
pub(crate) fn read_exited(
    check: &Check,
    reader: Reader,
    root: &Path,
    cwd: &Path,
    program: &str,
    code: i32,
    log: &Path,
    results: Option<PathBuf>,
) -> (Outcome, Vec<TestEntry>, Option<PathBuf>) {
    let unread = |error: &dyn std::fmt::Display| {
        let reason = format!("could not read the run's log: {error}");
        (Outcome { verdict: Verdict::Broken, reason, exit_code: Some(code) }, Vec::new(), None)
    };
    let run_log = RunLog::file(log);
    // The log's first line is read here, since a reader may not read the log at all (a runner with no `read_run`), so
    // a log that cannot be opened or read is `broken` whatever the reader.
    run_log.lines().next();
    let shown = check.results.as_deref().unwrap_or_default();
    let opened = results.as_deref().map(|path| {
        open_results(path).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => format!("the run wrote no results file at {shown}"),
            _ => format!("could not read the results file {shown}: {error}"),
        })
    });
    let read = results.filter(|_| matches!(opened, Some(Ok(_))));
    let cargo_home = run_cargo_home(check, &|name| std::env::var_os(name));
    let (outcome, entries) = exited_verdict(
        reader,
        counted_reader(check),
        &check.broken_when,
        cargo_home.as_deref(),
        code,
        &run_log,
        opened,
        cfg!(windows),
    );
    let roots = repo_roots(root);
    let roots = roots.each_ref().map(PathBuf::as_path);
    let inside = |named: &str| inside_repo(named, cwd, &roots);
    let broke = || broken_line(reader, &check.broken_when, &run_log).is_some();
    let outcome = cannot_execute(code, &run_log, program, &inside, &broke).unwrap_or(outcome);
    match run_log.error() {
        Some(error) => unread(&error),
        None => (outcome, entries, read),
    }
}

/// The results file at `path`, read through once as text (`read_as_text`) and rewound, so a file that cannot be read
/// (a folder, a read that fails partway, bytes that are not UTF-8) fails here, naming the file, wherever the fault
/// is; a parse error earlier in the file would stop `read_junit` before it. Neither read holds the whole file.
fn open_results(path: &Path) -> io::Result<Box<dyn BufRead>> {
    let mut file = BufReader::new(File::open(path)?);
    read_as_text(&mut file)?;
    file.rewind()?;
    Ok(Box::new(file))
}
