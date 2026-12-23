pub fn shown_reasons(why: &[String]) -> Vec<String> {
    const LIMIT: usize = 10;
    why.iter().take(LIMIT).cloned().chain(crate::and_more(why, LIMIT)).collect()
}
