/// The version in given `pytest --version` output, from its first non-empty line: `pytest 9.1.1` (pytest 7 and
/// later) or `This is pytest version 5.4.3, imported from /x/pytest/__init__.py` (earlier pytest) gives the version
/// when it starts with a digit. Any other output gives None; telling an absent tool apart is the caller's.
pub fn parse_version(output: &str) -> Option<String> {
    let line = output.lines().map(str::trim).find(|line| !line.is_empty())?;
    let rest = line
        .strip_prefix("pytest ")
        .or_else(|| line.strip_prefix("This is pytest version "))?;
    let version = rest.split(|c: char| c == ',' || c.is_whitespace()).next()?;
    version.starts_with(|c: char| c.is_ascii_digit()).then(|| version.to_string())
}
