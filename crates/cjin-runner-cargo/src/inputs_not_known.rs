pub(super) fn inputs_not_known(program: &str, ids: &[&str]) -> String {
    format!("{program} (inputs not known): results cover every tracked file for {}", ids.join(", "))
}

#[cfg(test)]
#[path = "inputs_not_known_tests.rs"]
mod tests;
