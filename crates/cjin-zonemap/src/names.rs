pub fn names(files: &[String], shown: usize) -> String {
    let mut text = files.iter().take(shown).cloned().collect::<Vec<_>>().join(", ");
    if files.len() > shown {
        text.push_str(&format!(" and {} more", files.len() - shown));
    }
    text
}
