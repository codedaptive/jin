/// The variables whose values name the person and the machine, taken out of shared text whatever their length;
/// `USERNAME` and `USERPROFILE` are Windows' names for the person and the home.
const PERSON_VARS: [&str; 5] = ["USER", "LOGNAME", "HOME", "USERNAME", "USERPROFILE"];

/// The values of `USER`, `LOGNAME`, `HOME`, `USERNAME` and `USERPROFILE`, in that order, as `lookup` gives them. An
/// unset or empty value is skipped, and so is one with no letter or digit (`HOME=/`): it names nobody. A value equal
/// to an earlier one appears once.
pub(super) fn person_values(lookup: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for value in PERSON_VARS.into_iter().filter_map(&lookup) {
        if value.chars().any(char::is_alphanumeric) && !values.contains(&value) {
            values.push(value);
        }
    }
    values
}
