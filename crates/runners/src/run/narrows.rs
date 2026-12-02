//! `narrows`: whether a run of a check with a named set of tests runs only those tests (spec s10).

use checks::Check;

use super::narrowed_words::narrowed_words;

/// True when a run of `check` with `names` runs only those tests: the same decision `run_command` makes, so the two
/// never disagree. False when the named set cannot be built and the check runs whole (spec s10: the report says it
/// could not narrow), e.g. a junit check, a `command` check, or a run that does not start its tool (`make test`);
/// false with no names, since nothing was asked to narrow. `run_check_with` reads it to decide whether the run's
/// missing tests are reported (`missing_for`); a caller that passes names through `RunOptions.names` reads it to say
/// whether its run could not narrow.
pub fn narrows(check: &Check, names: &[String]) -> bool {
    !names.is_empty() && narrowed_words(check, names).is_some()
}
