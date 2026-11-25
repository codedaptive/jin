use crate::{GitVcs, RevisionEntryKind, Vcs, VcsError};
use std::path::Path;

/// On a folder that does not exist a git run would be Unavailable, so Ok or Failed here means git never ran.
#[test]
fn track_paths_with_kinds_answers_before_git_runs() {
    use RevisionEntryKind::{ExecutableFile, File, Link};
    // (paths with their kinds, whether the answer is Ok; otherwise Failed)
    let rows: [(&[(&str, RevisionEntryKind)], bool); 3] =
        [(&[], true), (&[("a\0b", File)], false), (&[("run.sh", ExecutableFile), ("nul\0link", Link)], false)];
    for (paths, ok) in rows {
        let paths: Vec<(String, RevisionEntryKind)> = paths.iter().map(|(path, kind)| (path.to_string(), *kind)).collect();
        let reply = GitVcs::default().track_paths_with_kinds(Path::new("/nonexistent-vcs-track-paths-kinds"), &paths);
        match reply {
            Ok(()) => assert!(ok, "{paths:?}"),
            Err(VcsError::Failed(_)) => assert!(!ok, "{paths:?}"),
            other => panic!("{paths:?}: {other:?}"),
        }
    }
}
