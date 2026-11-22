use super::UsageError;

/// Options spec s6 gives `tn` that this build does not take on the verb asked. `--here` and `--max-age` are options
/// of status and proven and are refused by name on every other verb; the rest each need a lower crate's API that is
/// not on develop yet (Tessera reach, signatures). They are refused by name rather than as unknown: the user learns
/// the option is real and this build lacks it there.
const NOT_IN_THIS_BUILD: [&str; 7] = ["--reach", "--only", "--here", "--reach-ok", "--max-age", "--signed", "--trust"];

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
