/// The version in given `rustc --version` output: the second word of the first non-empty line, when the first word
/// is `rustc` and the second starts with a digit (`rustc 1.82.0 (f6e511eec 2024-10-15)` gives `1.82.0`). Any other
/// output gives None.
pub fn parse_rustc_version(output: &str) -> Option<String> {
    let line = output.lines().map(str::trim).find(|line| !line.is_empty())?;
    let mut words = line.split_whitespace();
    let tool = words.next()?;
    let version = words.next()?;
    let numbered = version.starts_with(|c: char| c.is_ascii_digit());
    (tool == "rustc" && numbered).then(|| version.to_string())
}
