use super::Checks;

/// How much of what was shown, or of why it failed, one report line keeps.
const TEXT_CHARS: usize = 400;

/// One case's report line: `item NN PASS <what was shown>` or `item NN FAIL <why>`, on one line (line breaks become
/// spaces), the text cut at 400 characters.
pub fn report_line(item: u32, checks: &Checks) -> String {
    let (word, text) = if checks.passed() { ("PASS", checks.shown()) } else { ("FAIL", checks.why()) };
    let text: String = text.chars().map(|c| if c == '\n' || c == '\r' { ' ' } else { c }).take(TEXT_CHARS).collect();
    format!("item {item:02} {word} {text}")
}
