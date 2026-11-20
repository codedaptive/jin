/// The version in given `cargo --version` or `cargo nextest --version` output: the second word of the first
/// non-empty line, when the first word is `cargo` or `cargo-nextest` and the second starts with a digit
/// (`cargo 1.82.0 (8f40fc59f 2024-08-21)` gives `1.82.0`). Any other output gives None; telling an absent tool
/// apart (`not available`) is the caller's, from how the program could not be started.
pub fn parse_version(output: &str) -> Option<String> {
    let line = output.lines().map(str::trim).find(|line| !line.is_empty())?;
    let mut words = line.split_whitespace();
    let tool = words.next()?;
    let version = words.next()?;
    let known_tool = tool == "cargo" || tool == "cargo-nextest";
    let numbered = version.starts_with(|c: char| c.is_ascii_digit());
    (known_tool && numbered).then(|| version.to_string())
}
