/// The version in `swift --version` output: the word after the first `Swift version `, wherever it is in its line
/// (Apple's toolchain prints `swift-driver version: 1.168.6 Apple Swift version 6.4.2 (...)`, swift.org's
/// `Swift version 6.0.3 (swift-6.0.3-RELEASE)`). None when no line has it or the word does not start with a digit.
pub fn parse_swift_version(output: &str) -> Option<String> {
    let after = output.lines().find_map(|line| line.split_once("Swift version ").map(|(_, after)| after))?;
    let version = after.split_whitespace().next()?;
    version.starts_with(|c: char| c.is_ascii_digit()).then(|| version.to_string())
}
