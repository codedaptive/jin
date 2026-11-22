/// The variables whose values name the person and the machine, taken out of shared text whatever their length.
const PERSON_VARS: [&str; 3] = ["USER", "LOGNAME", "HOME"];

/// The values of `USER`, `LOGNAME` and `HOME`, in that order, as `lookup` gives them. An unset or empty value is
/// skipped, and so is one with no letter or digit (`HOME=/`): it names nobody. A value equal to an earlier one
/// appears once.
pub(super) fn person_values(lookup: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for value in PERSON_VARS.into_iter().filter_map(&lookup) {
        if value.chars().any(char::is_alphanumeric) && !values.contains(&value) {
            values.push(value);
        }
    }
    values
}
