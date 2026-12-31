pub fn is_under(path: &str, under: &str) -> bool {
    under.is_empty() || path == under || path.starts_with(&format!("{under}/"))
}
