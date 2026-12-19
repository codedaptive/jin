use super::Key;
use std::collections::BTreeMap;

pub(super) fn selected<'a, T>(
    entries: &'a BTreeMap<Key, T>, tests: Option<&'a [String]>,
) -> Box<dyn Iterator<Item = (&'a Key, &'a T)> + 'a> {
    match tests {
        None => Box::new(entries.iter()),
        Some(names) => Box::new(names.iter().flat_map(move |name| {
            entries.range((name.clone(), String::new())..).take_while(move |(key, _)| key.0 == *name)
        })),
    }
}
