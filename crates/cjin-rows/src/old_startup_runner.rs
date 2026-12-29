pub fn old_startup_runner(name: &str) -> Option<&str> {
    if name.starts_with("build:") || name.starts_with("startup:") {
        return None;
    }
    name.strip_suffix(":startup").filter(|runner| !runner.is_empty())
}

#[cfg(test)]
#[path = "old_startup_runner_tests.rs"]
mod old_startup_runner_tests;
