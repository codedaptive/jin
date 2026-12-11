use std::ops::Range;

use super::{is_long_mixed_run, is_token_char, secret_token_start};

/// What a JWT's first part starts with: base64url of `{"`.
const JWT_START: &str = "eyJ";

/// The byte ranges of `word` (a word with no whitespace) to take out, in order and not overlapping. `word` is cut
/// into runs of token characters and each run is judged on its own: from where `secret_token_start` puts a token to
/// the run's end, or, when `is_long_mixed_run` takes the run for a key, the range `key_span` gives. A JWT, three runs
/// joined by single dots with `eyJ` in the first at its start or just after a `_` or `=`, gives a range for each part
/// (the first from its `eyJ`), so no part survives however short.
pub(super) fn secret_spans(word: &str) -> Vec<Range<usize>> {
    let runs = runs(word);
    let mut spans = Vec::new();
    let mut next = 0;
    while let Some(run) = runs.get(next) {
        if let Some(parts) = jwt_parts(word, &runs[next..]) {
            spans.extend(parts);
            next += 3;
            continue;
        }
        let text = &word[run.clone()];
        if let Some(at) = secret_token_start(text) {
            spans.push(run.start + at..run.end);
        } else if is_long_mixed_run(text) {
            spans.push(key_span(text, run.clone()));
        }
        next += 1;
    }
    spans
}

/// The range to take out of `run`, whose text `text` is taken for a key: after the first `=` when a name that is not a
/// key stands before it and the rest is a key on its own (`FOO=` stays), else the whole run, so a key's `==` padding
/// is never a place to cut.
fn key_span(text: &str, run: Range<usize>) -> Range<usize> {
    match text.split_once('=') {
        Some((name, rest)) if !name.is_empty() && !is_long_mixed_run(name) && is_long_mixed_run(rest) => {
            run.start + name.len() + 1..run.end
        }
        _ => run,
    }
}

/// The maximal stretches of token characters in `word`, in order.
fn runs(word: &str) -> Vec<Range<usize>> {
    let mut runs = Vec::new();
    let mut start = None;
    for (at, c) in word.char_indices() {
        match (is_token_char(c), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                runs.push(from..at);
                start = None;
            }
            _ => {}
        }
    }
    if let Some(from) = start {
        runs.push(from..word.len());
    }
    runs
}

/// The three parts of a JWT starting at `runs[0]`: the first from its `eyJ` (at the run's start or just after a `_`
/// or `=` in it) to the run's end, then the next two runs whole, each joined to the one before by exactly one dot.
fn jwt_parts(word: &str, runs: &[Range<usize>]) -> Option<[Range<usize>; 3]> {
    let [first, second, third, ..] = runs else {
        return None;
    };
    if &word[first.end..second.start] != "." || &word[second.end..third.start] != "." {
        return None;
    }
    let head = &word[first.clone()];
    let at = std::iter::once(0)
        .chain(head.match_indices(['_', '=']).map(|(at, _)| at + 1))
        .find(|&at| head[at..].starts_with(JWT_START))?;
    Some([first.start + at..first.end, second.clone(), third.clone()])
}
