use std::time::Instant;

pub(super) fn by_moment(entries: impl IntoIterator<Item = (Option<Instant>, String)>) -> Vec<String> {
    let mut entries: Vec<_> = entries.into_iter().collect();
    entries.sort_by_key(|(at, _)| (at.is_none(), *at));
    entries.into_iter().map(|(_, line)| line).collect()
}
