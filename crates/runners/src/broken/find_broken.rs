use crate::text::strip_colour;

/// The first line of `output` that says the run broke: the first, in output order, that contains a phrase from
/// `builtin` (the runner's own) or `extra` (the check's `broken_when`), ignoring case. The line comes back without
/// colour and trimmed, as the broken reason. Empty phrases are left out, since an empty phrase is in every line.
pub fn find_broken(output: &str, builtin: &[&str], extra: &[String]) -> Option<String> {
    let phrases: Vec<String> = builtin
        .iter()
        .copied()
        .chain(extra.iter().map(String::as_str))
        .filter(|phrase| !phrase.is_empty())
        .map(str::to_lowercase)
        .collect();
    strip_colour(output)
        .lines()
        .map(str::trim)
        .find(|line| {
            let line = line.to_lowercase();
            phrases.iter().any(|phrase| line.contains(phrase.as_str()))
        })
        .map(str::to_string)
}
