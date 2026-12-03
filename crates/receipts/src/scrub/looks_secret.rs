use super::{is_token_char, secret_token_start, secret_value_start, word_core};

/// The shortest run of token characters mixing letters and digits that is taken for a key: shorter than most
/// generated keys and longer than the identifiers test output is made of. A run that reads as a snake_case
/// identifier (`is_snake_case`) is not taken for one, however long.
const LONG_RUN: usize = 32;

/// The length from which one `_`-separated segment of a run is taken for part of a key: longer than the words
/// identifiers are made of, shorter than the random part of most generated keys.
const LONG_SEGMENT: usize = 16;

/// Whether `word` looks like a key or token: a PEM `PRIVATE KEY` marker, a `name=value` or `name: value` whose
/// name holds a secret word, a token (`secret_token_start`) on its own, after a `_`, or as the value after an `=`
/// or lone `:`, or a run of at least 32 token characters mixing letters and digits that is not a snake_case
/// identifier. The bias is toward masking; the accepted limit is that an all-lowercase key with underscores that
/// splits only into segments shorter than 16 characters reads as an identifier and is kept.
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
            && !is_snake_case(run)
    })
}

/// Whether a run of token characters reads as a snake_case identifier: no upper case, none of `- + / =`, and
/// every `_`-separated segment shorter than `LONG_SEGMENT`.
fn is_snake_case(run: &str) -> bool {
    !run.bytes().any(|byte| byte.is_ascii_uppercase() || b"-+/=".contains(&byte))
        && run.split('_').all(|segment| segment.len() < LONG_SEGMENT)
}
