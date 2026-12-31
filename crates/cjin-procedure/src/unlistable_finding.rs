pub(crate) fn unlistable_finding(id: &str, source: &str, why: &str) -> String {
    format!("{id}: its tests cannot be known: the last listing of {source} failed for the files it holds now ({why}). \
        Fix what stopped it, then prove.")
}
