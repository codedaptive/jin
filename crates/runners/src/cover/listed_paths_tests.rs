use std::path::PathBuf;

use super::listed_paths::listed_paths;

/// A row: its name, the tracked paths, the untracked paths and the list wanted.
type Row = (&'static str, Vec<&'static str>, Vec<&'static str>, Vec<&'static str>);

#[test]
fn listed_paths_sorts_both_lists_and_keeps_each_path_once() {
    let rows: [Row; 5] = [
        ("sorted across both inputs", vec!["c", "a/x"], vec!["b/", "a"], vec!["a", "a/x", "b/", "c"]),
        ("a path in both lists is kept once", vec!["a", "b"], vec!["b", "c"], vec!["a", "b", "c"]),
        ("a path twice in tracked is kept once", vec!["m", "m", "k"], vec![], vec!["k", "m"]),
        ("a path twice in untracked is kept once", vec![], vec!["z", "y", "z"], vec!["y", "z"]),
        ("empty inputs give empty", vec![], vec![], vec![]),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, tracked, untracked, want)| {
            let tracked: Vec<PathBuf> = tracked.into_iter().map(PathBuf::from).collect();
            let untracked: Vec<PathBuf> = untracked.into_iter().map(PathBuf::from).collect();
            let want: Result<Vec<String>, String> = Ok(want.into_iter().map(str::to_owned).collect());
            let got = listed_paths(&tracked, &untracked);
            (got != want).then(|| format!("{name}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[cfg(unix)]
#[test]
fn listed_paths_refuses_a_tracked_path_that_is_not_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let tracked = [PathBuf::from(OsStr::from_bytes(b"a\xff"))];
    let err = listed_paths(&tracked, &[PathBuf::from("b")]).expect_err("a non-UTF-8 tracked path is an error");
    assert!(err.contains("the path a\u{FFFD} is not UTF-8"), "{err}");
}

#[cfg(unix)]
#[test]
fn listed_paths_refuses_an_untracked_path_that_is_not_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let untracked = [PathBuf::from(OsStr::from_bytes(b"b\xff"))];
    let err = listed_paths(&[PathBuf::from("a")], &untracked).expect_err("a non-UTF-8 untracked path is an error");
    assert!(err.contains("the path b\u{FFFD} is not UTF-8"), "{err}");
}
