pub(super) fn set_build(runner: &str, tools: &[(String, String)]) -> Option<String> {
    if !runner.is_empty() {
        return None;
    }
    tools.iter().find(|(name, _)| name == "cjin").map(|(_, build)| build.clone())
}

#[cfg(test)]
#[path = "set_build_tests.rs"]
mod tests;
