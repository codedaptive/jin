pub(crate) fn built_for(entry: &str, target: &str, module: &str) -> bool {
    matches!(entry.strip_prefix(target), Some(".build" | "-p.build" | ".xctest"))
        || entry.strip_prefix(module).is_some_and(|s| s.starts_with('.'))
}

#[cfg(test)]
#[path = "built_for_tests.rs"]
mod tests;
