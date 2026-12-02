/// How many words one option takes before a launcher's program: 1 for a word in `flags` or a `name=value` word whose
/// name is in `valued`, 2 for a bare name in `valued` (its value is the next word), None for any other option, which
/// the launcher readers treat as a form they cannot read for certain.
pub(crate) fn option_words(option: &str, flags: &[&str], valued: &[&str]) -> Option<usize> {
    if flags.contains(&option) {
        return Some(1);
    }
    match option.split_once('=') {
        Some((name, _)) => valued.contains(&name).then_some(1),
        None => valued.contains(&option).then_some(2),
    }
}
