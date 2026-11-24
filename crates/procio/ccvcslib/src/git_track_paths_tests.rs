use crate::{GitVcs, Vcs, VcsError};
use std::path::Path;

/// On a folder that does not exist a git run would be Unavailable, so Ok or Failed here means git never ran.
#[test]
fn track_paths_answers_before_git_runs() {
    // (paths, whether the answer is Ok; otherwise Failed)
    let rows: [(&[&str], bool); 3] = [(&[], true), (&["a\0b"], false), (&["fine.txt", "nul\0.txt"], false)];
    for (paths, ok) in rows {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        let reply = GitVcs::default().track_paths(Path::new("/nonexistent-vcs-track-paths"), &paths);
        match reply {
            Ok(()) => assert!(ok, "{paths:?}"),
            Err(VcsError::Failed(_)) => assert!(!ok, "{paths:?}"),
            other => panic!("{paths:?}: {other:?}"),
        }
    }
}
