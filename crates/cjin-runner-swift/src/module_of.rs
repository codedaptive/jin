pub(crate) fn module_of(id: &str) -> &str {
    id.split(['.', '/']).next().unwrap_or(id)
}
