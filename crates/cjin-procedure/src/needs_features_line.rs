use std::collections::BTreeSet;

pub(crate) fn needs_features_line(names: &[String]) -> Option<String> {
    let names: BTreeSet<&str> = names.iter().map(String::as_str).collect();
    if names.is_empty() {
        return None;
    }
    let count = names.len();
    let noun = if count == 1 { "test target" } else { "test targets" };
    Some(format!(
        "{count} {noun} left out: they need features their package does not turn on by default: {}; \
         turn the feature on by default for Jin to prove them.",
        names.into_iter().collect::<Vec<_>>().join(", ")
    ))
}
