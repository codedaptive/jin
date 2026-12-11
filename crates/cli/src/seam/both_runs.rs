//! both_runs: a check's two learning runs as one (spec s8, the tracer paragraph).
use std::collections::BTreeSet;

/// `first` and `second`, a check's learning run and the one made once more at once, as one learning run. The run is
/// the second's, since its verdict is the one shown, except for `moved_results`: runners moves an earlier results
/// file before every learning run, so the second run would move the file the first run wrote, while the first run's
/// move is the user's earlier file; the first's is kept when there is one, else the second's. (A cargo runner has no
/// results file, so for the checks `second_run_due` admits neither run moves one.) `left_out` and `ignored` each hold
/// both runs' paths, sorted, each once (`union`). `unseen` is the second's, since the second run decides what was
/// seen; `read_error` is the second's, else the first's.
pub(crate) fn both_runs(first: runners::LearnRun, second: runners::LearnRun) -> runners::LearnRun {
    let moved_results = first.run.moved_results.or(second.run.moved_results);
    runners::LearnRun {
        run: runners::CheckRun { moved_results, ..second.run },
        left_out: union(first.left_out, second.left_out),
        ignored: union(first.ignored, second.ignored),
        unseen: second.unseen,
        read_error: second.read_error.or(first.read_error),
    }
}

/// `a` and `b` sorted, each path once, without a path under another of them, which names a folder holding it.
fn union(a: Vec<String>, b: Vec<String>) -> Vec<String> {
    let all: BTreeSet<String> = a.into_iter().chain(b).collect();
    all.iter().filter(|path| !all.iter().any(|folder| is_under(path, folder))).cloned().collect()
}

/// Whether `path` is inside the folder `folder`.
fn is_under(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}
