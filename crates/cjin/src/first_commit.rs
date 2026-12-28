pub(crate) fn first_commit(repo: &cjin_repo::Repo) -> Result<&str, String> {
    repo.id.as_deref().ok_or_else(|| {
        crate::tool_fault::tool_fault(
            "no-commit",
            "the repository's first commit, then the same command",
            "This repository has no commit yet, so it has no store and no build folder, and Jin makes neither.",
        )
    })
}
