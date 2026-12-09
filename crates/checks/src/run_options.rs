//! `run_options`: the words of a cargo check's run command, with the values of the options that name packages.

/// The words of `run` after the program up to the first `--` (cargo passes what follows to the test binaries), in
/// order. `-p`, `--package`, `--manifest-path` and `--exclude` come with their value: the text after `=` in the same word, else
/// the next word, which is then not given on its own. Every other word comes as itself, with no value.
///
/// Err, saying `{flag} has no value`, when one of those four has none: it is the last word before the end or `--`,
/// or its `=` value is empty.
pub(crate) fn run_options(run: &[String]) -> Result<Vec<(&str, Option<&str>)>, String> {
    let mut options = Vec::new();
    let mut words = run.iter().skip(1).take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        let (flag, inline) = word.split_once('=').map_or((word.as_str(), None), |(flag, value)| (flag, Some(value)));
        if !matches!(flag, "-p" | "--package" | "--manifest-path" | "--exclude") {
            options.push((word.as_str(), None));
            continue;
        }
        let value = inline.or_else(|| words.next().map(String::as_str)).filter(|value| !value.is_empty());
        let Some(value) = value else {
            return Err(format!("{flag} has no value"));
        };
        options.push((flag, Some(value)));
    }
    Ok(options)
}

#[cfg(test)]
#[path = "run_options_tests.rs"]
mod run_options_tests;
