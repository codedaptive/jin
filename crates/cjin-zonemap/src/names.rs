pub fn names(files: &[String], shown: usize) -> String {
    let mut text = files.iter().take(shown).cloned().collect::<Vec<_>>().join(", ");
    if let Some(more) = cjin_cases::and_more(files, shown) {
        text.push(' ');
        text.push_str(&more);
    }
    text
}
