use crate::tool_fault::tool_fault;

pub(crate) fn level_filter<'a>(
    levels: &'a [String],
    word: Option<&str>,
) -> Result<impl Fn(&[String]) -> bool + 'a, String> {
    let allowed = match word {
        None => None,
        Some(word) => {
            let Some(at) = levels.iter().position(|level| level == word) else {
                let choices = levels.join(", ");
                return Err(tool_fault(
                    "usage",
                    &format!("cjin tests-for <file>... --level <word>, <word> one of {choices}"),
                    &format!("--level takes one of jin.toml's levels ({choices}), not {word:?}."),
                ));
            };
            Some(&levels[..=at])
        }
    };
    Ok(move |words: &[String]| allowed.is_none_or(|prefix| words.iter().any(|word| prefix.contains(word))))
}
