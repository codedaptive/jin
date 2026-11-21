use super::UsageError;

/// Options spec s6 gives `tn` that milestone 1 does not build. Each needs a lower crate's API that is not on
/// develop yet (Tessera reach, receipt age and platform, signatures, the names of a store-only receipt's tests for
/// `show --tests`), so they are refused by name rather than as unknown: the user learns the option is real and the
/// build lacks it.
const NOT_IN_THIS_BUILD: [&str; 8] =
    ["--reach", "--only", "--here", "--reach-ok", "--max-age", "--signed", "--trust", "--tests"];

/// The error for an option word `tn <verb>` does not take: not in this build, or unknown.
pub(crate) fn option_error(word: &str, verb: &str) -> UsageError {
    let name = word.split_once('=').map_or(word, |(name, _)| name);
    if NOT_IN_THIS_BUILD.contains(&name) {
        return UsageError {
            what: format!("{name} is not in this build of tn"),
            fix: format!("run without {name}"),
        };
    }
    UsageError { what: format!("unknown option {word} for tn {verb}"), fix: "tn help".to_string() }
}
