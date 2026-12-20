pub fn jin_build(version: &str, release: Option<&str>, digest: Option<&str>) -> Option<String> {
    release.or(digest).map(|id| format!("cjin {version} ({id})"))
}

#[cfg(test)]
#[path = "jin_build_tests.rs"]
mod tests;
