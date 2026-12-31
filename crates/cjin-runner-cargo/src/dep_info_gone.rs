use super::CargoBuild;
use std::path::Path;

pub(super) fn dep_info_gone(build: &CargoBuild, exists: impl Fn(&Path) -> bool) -> Option<String> {
    build.unknown.clone().or_else(|| {
        build.binaries.values()
            .map(|binary| binary.with_extension("d"))
            .find(|info| !exists(info))
            .map(|info| format!("{}: harness dep-info is gone", info.display()))
    })
}

#[cfg(test)]
#[path = "dep_info_gone_tests.rs"]
mod tests;
