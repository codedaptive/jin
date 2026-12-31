pub(crate) fn owner_rank<'a>(scope: &'a str, owner: &'a str) -> (bool, &'a str, &'a str) {
    (scope != "test", owner, scope)
}
