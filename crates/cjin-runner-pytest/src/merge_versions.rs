pub(crate) fn merge_versions<T: Eq>(prior: Option<&Option<T>>, pair: T) -> Option<T> {
    match prior {
        None => Some(pair),
        Some(known) => (known.as_ref() == Some(&pair)).then_some(pair),
    }
}
