const ENV: &str = "[env]";

/// The shortest environment value that is replaced anywhere: shorter ones (`1`, `true`, `en_US`) are ordinary words
/// that would wipe out unrelated text and say nothing about the caller.
const MIN_ENV_CHARS: usize = 8;

/// Markers the earlier scrub steps wrote: copied whole, so a value such as `host` never matches inside one.
const MARKERS: [&str; 2] = ["[path]", "[host]"];

/// `text` with each environment value of at least `MIN_ENV_CHARS` characters, and each person value whatever its
/// length, replaced by `[env]`. A person value shorter than `MIN_ENV_CHARS` is replaced only where it stands as a
/// word of its own: the characters on each side are not a letter, digit or `_`, or are the text's edge. One pass
/// from left to right; at each place the longest value that matches there is replaced.
pub(super) fn replace_env_values(text: &str, env_values: &[String], person_values: &[String]) -> String {
    let long = env_values.iter().filter(|value| value.chars().count() >= MIN_ENV_CHARS).map(|value| (value, false));
    let person = person_values.iter().map(|value| (value, value.chars().count() < MIN_ENV_CHARS));
    let candidates: Vec<(&String, bool)> = long.chain(person).filter(|(value, _)| !value.is_empty()).collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        if let Some(marker) = marker_at(&text[at..]) {
            out.push_str(marker);
            at += marker.len();
        } else if let Some(len) = longest_match(text, at, &candidates) {
            out.push_str(ENV);
            at += len;
        } else {
            out.push(c);
            at += c.len_utf8();
        }
    }
    out
}

fn marker_at(rest: &str) -> Option<&'static str> {
    MARKERS.into_iter().find(|marker| rest.starts_with(marker))
}

/// The byte length of the longest candidate that starts at byte `at` and, when `bounded`, stands as a word there.
fn longest_match(text: &str, at: usize, candidates: &[(&String, bool)]) -> Option<usize> {
    candidates
        .iter()
        .filter(|(value, bounded)| {
            text[at..].starts_with(value.as_str()) && (!bounded || is_word(text, at, value.len()))
        })
        .map(|(value, _)| value.len())
        .max()
}

/// Whether `text[at..at + len]` has no word character (letter, digit or `_`) right before or right after it.
fn is_word(text: &str, at: usize, len: usize) -> bool {
    let is_word_char = |c: char| c.is_alphanumeric() || c == '_';
    let before = text[..at].chars().next_back();
    let after = text[at + len..].chars().next();
    !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char)
}
