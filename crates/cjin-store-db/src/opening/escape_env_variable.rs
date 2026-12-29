pub(super) fn escape_env_variable(variable: &str) -> String {
    variable.escape_debug().to_string().replace("; ", "\\u{3b} ")
}

#[cfg(test)]
#[path = "escape_env_variable_tests.rs"]
mod tests;
