use super::{is_token_char, secret_token_start, secret_value_start, word_core};

/// The shortest run of token characters mixing letters and digits that is taken for a key: shorter than most
/// generated keys and longer than the identifiers test output is made of.
const LONG_RUN: usize = 32;

/// Whether `word` looks like a key or token: a PEM `PRIVATE KEY` marker, a `name=value` or `name: value` whose
/// name holds a secret word, a token (`secret_token_start`) on its own or as the value after an `=` or lone `:`,
/// or a run of at least 32 token characters mixing letters and digits.
pub fn looks_secret(word: &str) -> bool {
    if word.contains("PRIVATE KEY") {
        return true;
    }
    if secret_value_start(word).is_some_and(|at| !word[at..].trim().is_empty()) {
        return true;
    }
    let (start, end) = word_core(word);
    secret_token_start(&word[start..end]).is_some() || has_long_mixed_run(word)
}

fn has_long_mixed_run(word: &str) -> bool {
    word.split(|c: char| !is_token_char(c)).any(|run| {
        run.len() >= LONG_RUN
            && run.bytes().any(|byte| byte.is_ascii_alphabetic())
            && run.bytes().any(|byte| byte.is_ascii_digit())
    })
}
