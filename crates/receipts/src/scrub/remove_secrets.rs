use super::{secret_spans, secret_token_start, secret_value_start, word_core};

/// What a removed secret is replaced by.
const REMOVED: &str = "[removed]";

const PEM_BEGIN: &str = "-----BEGIN ";
const PEM_END: &str = "-----END ";
const PEM_DASHES: &str = "-----";

/// `text` with each secret replaced by `[removed]`: a whole PEM private-key block, the value after a secret name
/// (`password=`, `api_key:`) whole, and each run of token characters that looks like a key or token, less a name and
/// its first `=` before a key or token, the text either side kept (`OPENAI=[removed]`, `"[removed]",`); a JWT's parts
/// each go and its dots stay. Whitespace and everything else is unchanged.
pub fn remove_secrets(text: &str) -> String {
    let text = remove_private_keys(text);
    let mut out = String::with_capacity(text.len());
    let mut value_next = false;
    for piece in pieces(&text) {
        if piece.starts_with(char::is_whitespace) {
            out.push_str(piece);
        } else {
            value_next = scrub_word(piece, value_next, &mut out);
        }
    }
    out
}

/// Writes `word` scrubbed to `out`; true when the next word is a secret value (`password:` was this one).
fn scrub_word(word: &str, value_next: bool, out: &mut String) -> bool {
    if let Some(at) = secret_value_start(word) {
        out.push_str(&word[..at]);
        if word[at..].is_empty() {
            return true;
        }
        out.push_str(REMOVED);
        return false;
    }
    if !value_next {
        let mut kept = 0;
        for span in secret_spans(word) {
            out.push_str(&word[kept..span.start]);
            out.push_str(REMOVED);
            kept = span.end;
        }
        out.push_str(&word[kept..]);
        return false;
    }
    let (start, end) = word_core(word);
    if start == end {
        // Punctuation alone, such as the opening quote in `password: " value"`: the value is still to come.
        out.push_str(word);
        return value_next;
    }
    // A token after a separator (`OPENAI=sk-...`) keeps its name and separator.
    let token = start + secret_token_start(&word[start..end]).unwrap_or(0);
    out.push_str(&word[..token]);
    out.push_str(REMOVED);
    out.push_str(&word[end..]);
    false
}

/// `text` cut into runs of whitespace and runs of everything else, in order.
fn pieces(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let space = rest.chars().next()?.is_whitespace();
        let len = rest.find(|c: char| c.is_whitespace() != space).unwrap_or(rest.len());
        let (piece, tail) = rest.split_at(len);
        rest = tail;
        Some(piece)
    })
}

/// `text` with each PEM private-key block, from its BEGIN line through its END line, replaced by `[removed]`. A
/// block with no END line is removed to the end of the text.
fn remove_private_keys(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(begin) = private_key_begin(rest) {
        out.push_str(&rest[..begin]);
        out.push_str(REMOVED);
        rest = &rest[block_end(rest, begin)..];
    }
    out.push_str(rest);
    out
}

fn private_key_begin(text: &str) -> Option<usize> {
    text.match_indices(PEM_BEGIN).map(|(at, _)| at).find(|&at| {
        text[at + PEM_BEGIN.len()..]
            .split_once(PEM_DASHES)
            .is_some_and(|(label, _)| label.ends_with("PRIVATE KEY"))
    })
}

fn block_end(text: &str, begin: usize) -> usize {
    text[begin..]
        .find(PEM_END)
        .and_then(|end| {
            let label = begin + end + PEM_END.len();
            text[label..].find(PEM_DASHES).map(|dashes| label + dashes + PEM_DASHES.len())
        })
        .unwrap_or(text.len())
}
