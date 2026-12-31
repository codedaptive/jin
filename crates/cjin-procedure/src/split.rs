pub(crate) fn split(state: &str) -> (&str, &str) {
    let at = state.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(state.len());
    state.split_at(at)
}
