use super::seam_error_from_vcs::seam_error_from_vcs;
use super::SeamError;
use ccvcslib::VcsError;

#[test]
fn seam_error_from_vcs_names_each_case() {
    let rows = [
        ("not a working copy", VcsError::NotAWorkingCopy, true, SeamError::NotGitRepo),
        ("git not installed", VcsError::Unavailable, false, SeamError::NotAvailable { tool: "git".into() }),
        (
            "git installed but stopped",
            VcsError::Unavailable,
            true,
            SeamError::Broke("git: version control unavailable".into()),
        ),
        (
            "git failed",
            VcsError::Failed("fatal: bad object".into()),
            true,
            SeamError::Broke("git: fatal: bad object".into()),
        ),
    ];
    for (name, e, git_installed, want) in rows {
        assert_eq!(seam_error_from_vcs(&e, git_installed), want, "{name}");
    }
}
