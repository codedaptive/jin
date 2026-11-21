use super::seam_error_from_git::seam_error_from_git;
use super::SeamError;
use procio::{GitError, ProcError};
use std::time::Duration;

#[test]
fn not_a_repository_is_not_git_repo() {
    let e = GitError::NotARepository { repo: "/tmp/plain".into() };
    assert_eq!(seam_error_from_git(&e), SeamError::NotGitRepo);
}

#[test]
fn git_not_installed_is_not_available() {
    let e = GitError::Run(ProcError::NotFound { program: "git".into() });
    assert_eq!(seam_error_from_git(&e), SeamError::NotAvailable { tool: "git".into() });
}

#[test]
fn a_bad_exit_broke_the_run_with_gits_words() {
    let e = GitError::Exit {
        args: vec!["-C".into(), "/r".into(), "ls-files".into()],
        code: Some(129),
        stderr: b"usage\n".to_vec(),
    };
    assert_eq!(seam_error_from_git(&e), SeamError::Broke("git -C /r ls-files: exit 129: usage".into()));
}

#[test]
fn bad_output_broke_the_run() {
    let e = GitError::BadOutput { args: vec!["rev-parse".into()], stdout: Vec::new() };
    assert_eq!(seam_error_from_git(&e), SeamError::Broke("git rev-parse: unexpected output".into()));
}

#[test]
fn a_timeout_is_not_not_available() {
    let e = GitError::Run(ProcError::TimedOut { program: "git".into(), after: Duration::from_secs(5) });
    assert_eq!(seam_error_from_git(&e), SeamError::Broke("git: timed out after 5s".into()));
}
