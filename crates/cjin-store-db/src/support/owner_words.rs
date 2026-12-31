use cjin_rows::BUILT;

pub(crate) fn owner_words(scope: &str, owner: &str) -> String {
    match scope {
        "build_writes" => return format!("the build writes of {owner}"),
        "group" => {
            let build = owner.strip_prefix(BUILT);
            if let Some(root) = build.and_then(|s| s.strip_prefix("cargo:")).filter(|s| !s.is_empty()) {
                return format!("the cargo build inputs of {root}");
            }
            if let Some(targets) = build.and_then(|s| s.strip_prefix("swift:")).filter(|s| !s.is_empty()) {
                return format!("the swift build inputs of {targets}");
            }
            let bare_runner = |s: &&str| !s.is_empty() && !s.contains(':');
            if let Some(runner) = build.filter(bare_runner) {
                return format!("the {runner} build inputs");
            }
            if let Some(runner) = owner.strip_prefix("startup:").filter(bare_runner).or_else(|| cjin_rows::old_startup_runner(owner)) {
                return format!("the startup inputs of {runner}");
            }
        }
        "inventory" => {
            if let Some((runner, root)) = owner.split_once(':').filter(|(r, p)| !r.is_empty() && !p.is_empty()) {
                return format!("the {runner} listing of {root}");
            }
        }
        _ => {}
    }
    owner.to_owned()
}

#[cfg(test)]
#[path = "owner_words_tests.rs"]
mod tests;
