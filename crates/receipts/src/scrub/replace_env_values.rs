use std::cmp::Reverse;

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

/// A stretch of the text, by byte range, and the marker that replaces it.
struct Span {
    start: usize,
    end: usize,
    marker: &'static str,
}

/// `text` with each environment value of at least `MIN_ENV_CHARS` characters, each person value whatever its
/// length, and the host name taken out. A person value or host name shorter than `MIN_ENV_CHARS` matches only where
/// it stands as a word of its own: the characters on each side are not a letter, digit or `_`, or are the text's
/// edge. Every match is found on the text as written, overlapping ones included; matches that overlap make one
/// stretch, and each stretch is replaced once by one marker, so no part of any match shows: `[host]` when the
/// stretch holds a whole match of the host name, else `[path]` when its first match (the leftmost, and of those the
/// longest) is as a whole an absolute path (`is_absolute`), else `[env]`. Matches that only touch stay apart.
pub(super) fn replace_env_values(text: &str, env_values: &[String], person_values: &[String], host: &str) -> String {
    let long = env_values.iter().filter(|v| v.chars().count() >= MIN_ENV_CHARS).map(|v| value(v, false));
    let person = person_values.iter().map(|v| value(v, v.chars().count() < MIN_ENV_CHARS));
    let candidates: Vec<Candidate> = long
        .chain(person)
        .chain([Candidate { value: host, bounded: host.chars().count() < MIN_ENV_CHARS, marker: HOST }])
        .filter(|c| !c.value.is_empty())
        .collect();
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for span in stretches(matches(text, &candidates)) {
        out.push_str(&text[copied..span.start]);
        out.push_str(span.marker);
        copied = span.end;
    }
    out.push_str(&text[copied..]);
    out
}

/// A value to take out: `[path]` when it is an absolute path, else `[env]`.
fn value(value: &str, bounded: bool) -> Candidate<'_> {
    Candidate { value, bounded, marker: if is_absolute(value) { PATH } else { ENV } }
}

/// Every place a candidate matches in `text`, when `bounded` only as a word, ordered by start and, at one start,
/// longest first.
fn matches(text: &str, candidates: &[Candidate]) -> Vec<Span> {
    let mut found: Vec<Span> = text
        .char_indices()
        .flat_map(|(at, _)| {
            candidates
                .iter()
                .filter(move |c| text[at..].starts_with(c.value) && (!c.bounded || is_word(text, at, c.value.len())))
                .map(move |c| Span { start: at, end: at + c.value.len(), marker: c.marker })
        })
        .collect();
    found.sort_by_key(|m| (m.start, Reverse(m.end)));
    found
}

/// `matches`, ordered as `matches` gives them, joined where they overlap: each stretch keeps its first match's
/// marker unless a match of the host lies in it, which makes it `[host]`.
fn stretches(matches: Vec<Span>) -> Vec<Span> {
    let mut spans: Vec<Span> = Vec::new();
    for m in matches {
        match spans.last_mut() {
            Some(last) if m.start < last.end => {
                last.end = last.end.max(m.end);
                if m.marker == HOST {
                    last.marker = HOST;
                }
            }
            _ => spans.push(m),
        }
    }
    spans
}

/// Whether `text[at..at + len]` has no word character (letter, digit or `_`) right before or right after it.
fn is_word(text: &str, at: usize, len: usize) -> bool {
    let is_word_char = |c: char| c.is_alphanumeric() || c == '_';
    let before = text[..at].chars().next_back();
    let after = text[at + len..].chars().next();
    !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char)
}
