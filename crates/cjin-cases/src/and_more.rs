pub fn and_more<T>(items: &[T], shown: usize) -> Option<String> {
    (items.len() > shown).then(|| format!("and {} more", items.len() - shown))
}
