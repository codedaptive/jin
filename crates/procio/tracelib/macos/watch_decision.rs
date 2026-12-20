use super::watch::Watch;
use std::ffi::OsStr;
use std::path::Path;

pub(crate) fn watch_decision<'a>(
    name: Option<&str>,
    real: Option<&Path>,
    accepted_unseen: bool,
    protected: bool,
    started_by_test: bool,
    built: Option<&OsStr>,
    (mut created, overflowed): (impl Iterator<Item = &'a Path>, bool),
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
    let (Some(built), Some(real)) = (built, real) else { return Watch::Traced };
    if overflowed
        || std::env::split_paths(built).any(|folder| real.starts_with(folder))
        || created.any(|folder| real.starts_with(folder))
    {
        Watch::Traced
    } else {
        Watch::Arguments
    }
}
