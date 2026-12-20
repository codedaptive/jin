use crate::build_id::is_build_id;

pub fn jin_build(version: &str, release: Option<&str>, digest: Option<&str>) -> Option<String> {
    release.filter(|id| is_build_id(id))
        .or(digest.filter(|id| is_build_id(id)))
        .map(|id| format!("cjin {version} ({id})"))
}

#[cfg(test)]
#[path = "jin_build_tests.rs"]
mod tests;
