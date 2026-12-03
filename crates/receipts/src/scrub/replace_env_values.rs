use super::{is_absolute, ENV, HOST, PATH};

/// The shortest environment value, or host name, that is replaced anywhere: shorter ones (`1`, `true`, `en_US`,
/// `dev`) are ordinary words that would wipe out unrelated text and say nothing about the caller.
const MIN_ENV_CHARS: usize = 8;

/// One string to take out: what it is, whether it must stand as a word of its own, and what replaces it.
struct Candidate<'a> {
    value: &'a str,
    bounded: bool,
    marker: &'static str,
}

/// `text` with each environment value of at least `MIN_ENV_CHARS` characters, each person value whatever its
/// length, and the host name replaced whole: the host by `[host]`, a value by `[path]` when it is as a whole an
/// absolute path (`is_absolute`), else by `[env]`. A person value or host name shorter than `MIN_ENV_CHARS` is
/// replaced only where it stands as a word of its own: the characters on each side are not a letter, digit or `_`,
/// or are the text's edge. One pass from left to right; at each place the longest match is replaced, and of two of
/// the same length the host, so a host holding the person's name goes whole as `[host]`.
pub(super) fn replace_env_values(text: &str, env_values: &[String], person_values: &[String], host: &str) -> String {
    let long = env_values.iter().filter(|v| v.chars().count() >= MIN_ENV_CHARS).map(|v| value(v, false));
    let person = person_values.iter().map(|v| value(v, v.chars().count() < MIN_ENV_CHARS));
    let host = Candidate { value: host, bounded: host.chars().count() < MIN_ENV_CHARS, marker: HOST };
    let candidates: Vec<Candidate> = long.chain(person).chain([host]).filter(|c| !c.value.is_empty()).collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        if let Some(found) = longest_match(text, at, &candidates) {
            out.push_str(found.marker);
            at += found.value.len();
        } else {
            out.push(c);
            at += c.len_utf8();
        }
    }
    out
}

/// A value to take out: `[path]` when it is an absolute path, else `[env]`.
fn value(value: &str, bounded: bool) -> Candidate<'_> {
    Candidate { value, bounded, marker: if is_absolute(value) { PATH } else { ENV } }
}

/// The longest candidate that starts at byte `at` and, when `bounded`, stands as a word there; of two of the same
/// length, the host.
fn longest_match<'a, 'b>(text: &str, at: usize, candidates: &'b [Candidate<'a>]) -> Option<&'b Candidate<'a>> {
    candidates
        .iter()
        .filter(|c| text[at..].starts_with(c.value) && (!c.bounded || is_word(text, at, c.value.len())))
        .max_by_key(|c| (c.value.len(), c.marker == HOST))
}

/// Whether `text[at..at + len]` has no word character (letter, digit or `_`) right before or right after it.
fn is_word(text: &str, at: usize, len: usize) -> bool {
    let is_word_char = |c: char| c.is_alphanumeric() || c == '_';
    let before = text[..at].chars().next_back();
    let after = text[at + len..].chars().next();
    !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char)
}
