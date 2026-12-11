/// The shortest run of token characters mixing letters and digits that is taken for a key: shorter than most
/// generated keys and longer than the identifiers test output is made of. A run that reads as a snake_case
/// identifier (`is_snake_case`) is not taken for one, however long.
const LONG_RUN: usize = 32;

/// The length from which one `_`-separated segment of a run is taken for part of a key: longer than the words
/// identifiers are made of, shorter than the random part of most generated keys.
const LONG_SEGMENT: usize = 16;

/// Whether `run`, one run of token characters, is taken for a key: at least `LONG_RUN` characters, holding an ASCII
/// letter and an ASCII digit, and not a snake_case identifier.
pub(super) fn is_long_mixed_run(run: &str) -> bool {
    run.len() >= LONG_RUN
        && run.bytes().any(|byte| byte.is_ascii_alphabetic())
        && run.bytes().any(|byte| byte.is_ascii_digit())
        && !is_snake_case(run)
}

/// Whether a run of token characters reads as a snake_case identifier: no upper case, none of `- + / =`, and
/// every `_`-separated segment shorter than `LONG_SEGMENT`.
fn is_snake_case(run: &str) -> bool {
    !run.bytes().any(|byte| byte.is_ascii_uppercase() || b"-+/=".contains(&byte))
        && run.split('_').all(|segment| segment.len() < LONG_SEGMENT)
}
