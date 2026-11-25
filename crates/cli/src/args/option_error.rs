use super::UsageError;

/// Options spec s6 gives `ccjin` that this build does not take on the verb asked. `--here` and `--max-age` are options
/// of status and proven and are refused by name on every other verb. `--reach`, `--only` and `--reach-ok` wait on
/// Tessera reach. They are refused by name rather than as unknown: the user learns the option is real and this build
/// lacks it there.
const NOT_IN_THIS_BUILD: [&str; 5] = ["--reach", "--only", "--here", "--reach-ok", "--max-age"];

/// The error for an option word `ccjin <verb>` does not take: not in this build, or unknown.
pub(crate) fn option_error(word: &str, verb: &str) -> UsageError {
    let name = word.split_once('=').map_or(word, |(name, _)| name);
    if NOT_IN_THIS_BUILD.contains(&name) {
        return UsageError {
            what: format!("{name} is not in this build of ccjin"),
            fix: format!("run without {name}"),
        };
    }
    UsageError { what: format!("unknown option {word} for ccjin {verb}"), fix: "ccjin help".to_string() }
}
