use super::watch::Watch;
use std::ffi::OsStr;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn watch_decision(
    name: Option<&str>,
    real: Option<&Path>,
    accepted_unseen: bool,
    protected: bool,
    started_by_test: bool,
    built: Option<&OsStr>,
    root: Option<&Path>,
    nested_root: bool,
) -> Watch {
    if matches!(name, Some("rustc" | "rustdoc")) {
        return Watch::Traced;
    }
    if accepted_unseen {
        return Watch::Arguments;
    }
    if protected {
        let arguments = started_by_test
            && (built.is_some() || !matches!(name, Some("swiftc" | "swift-frontend")));
        return if arguments { Watch::Arguments } else { Watch::Traced };
    }
    if nested_root {
        return Watch::Traced;
    }
    if root.is_some_and(|image| !under_built(image, built)) {
        return Watch::Traced;
    }
    if built.is_some() && real.is_some_and(|path| !under_built(path, built)) {
        return Watch::Arguments;
    }
    Watch::Traced
}

fn under_built(image: &Path, built: Option<&OsStr>) -> bool {
    built.is_some_and(|paths| std::env::split_paths(paths).any(|folder| image.starts_with(folder)))
}
