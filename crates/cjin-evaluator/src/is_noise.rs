use std::path::Path;
pub(super) fn is_noise<'a>(path: &Path, temp: &Path, top: impl Fn() -> &'a Path) -> bool {
    let text = path.to_string_lossy().replace('\\', "/");
    let system_temp = ["/tmp/", "/private/tmp/", "/private/var/folders/", "/var/folders/"];
    ["/dev/", "/proc/", "/System/"].iter().any(|p| text.starts_with(p))
        || text.split('/').any(cjin_tree::python_cache)
        || [".cargo/.global-cache", ".cargo/.package-cache", ".cargo/registry/index/", ".cargo/registry/cache/", ".cargo/git/db/"]
            .iter()
            .any(|cargo_state| text.contains(cargo_state))
        || (path.starts_with(temp) && !top().starts_with(temp))
        || (system_temp.iter().any(|p| text.starts_with(p)) && !path.starts_with(top()))
}

#[cfg(test)]
#[path = "is_noise_tests.rs"]
mod tests;
