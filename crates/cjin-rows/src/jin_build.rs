const UNREAD: &str = "unread";

pub fn jin_build(version: &str, release: Option<&str>, digest: Option<&str>) -> String {
    let id = release.or(digest).unwrap_or(UNREAD);
    format!("cjin {version} ({id})")
}

#[cfg(test)]
#[path = "jin_build_tests.rs"]
mod tests;
