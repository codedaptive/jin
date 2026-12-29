use std::path::Path;

pub(super) fn commit_all(top: &Path) {
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(scratch_procs::git(top).args(args).status().unwrap().success());
    }
}
