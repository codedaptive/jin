/// The version in `go version` output: the third word of `go version go1.27.3 darwin/arm64`, with its leading `go`
/// stripped when a digit follows it (`1.27.3`); a word that is not so (`devel` in a development build's
/// `go version devel go1.28-abcdef ...`) is given as it is. None when the output does not start `go version `.
pub(crate) fn parse_go_version(output: &str) -> Option<String> {
    let word = output.strip_prefix("go version ")?.split_whitespace().next()?;
    let numbered = word.strip_prefix("go").filter(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
    Some(numbered.unwrap_or(word).to_string())
}
