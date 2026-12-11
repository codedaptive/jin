//! cargo_compiled: whether a run's output shows cargo compiling a crate (spec s8, the second learning run).

/// True when some line of `log`, after its leading whitespace, is the line cargo prints as it compiles a crate:
/// `Compiling <name> v<version>`, the name one word and the version starting with a digit; anything may follow it,
/// such as the crate's folder in parentheses.
pub(crate) fn cargo_compiled(log: &str) -> bool {
    log.lines().any(|line| {
        let Some(rest) = line.trim_start().strip_prefix("Compiling ") else {
            return false;
        };
        let mut words = rest.split_whitespace();
        words.next().is_some()
            && words
                .next()
                .and_then(|version| version.strip_prefix('v'))
                .is_some_and(|number| number.starts_with(|c: char| c.is_ascii_digit()))
    })
}
