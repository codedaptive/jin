//! no_match_next: the next step when no check matches what was asked (exit 2, spec s9).

/// The next step, without its `next: ` prefix, when no check matches: each word in `asked` quoted and joined ", ",
/// or with none, no word named.
pub fn no_match_next(asked: &[String]) -> String {
    if asked.is_empty() {
        return "no check matches: see ccjin checks".to_string();
    }
    let words: Vec<String> = asked.iter().map(|w| format!("\"{w}\"")).collect();
    format!("no check matches {}: see ccjin checks", words.join(", "))
}
