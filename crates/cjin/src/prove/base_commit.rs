pub(super) fn base_commit(plan: bool, resolve: impl FnOnce() -> Result<String, String>) -> Result<Option<String>, String> {
    if plan {
        return Ok(None);
    }
    resolve().map(Some).map_err(crate::git_fault::git_fault)
}
