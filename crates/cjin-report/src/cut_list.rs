pub fn cut_list<T: AsRef<str>>(items: &[T], shown: usize) -> (Vec<&str>, Option<String>) {
    let first = items.iter().take(shown).map(AsRef::as_ref).collect();
    let more = (items.len() > shown).then(|| format!("and {} more", items.len() - shown));
    (first, more)
}
