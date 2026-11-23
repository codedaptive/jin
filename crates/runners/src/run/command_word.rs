use super::option_words::option_words;

/// The index of the first word from `run[from]` that does not start with `-`, skipping each option in `flags` or
/// `valued` with its value (`option_words`); None at any other option, `--` included, or at the run's end.
pub(crate) fn command_word(run: &[String], from: usize, flags: &[&str], valued: &[&str]) -> Option<usize> {
    let mut next = from;
    loop {
        let word = run.get(next)?;
        if !word.starts_with('-') {
            return Some(next);
        }
        next += option_words(word, flags, valued)?;
    }
}
