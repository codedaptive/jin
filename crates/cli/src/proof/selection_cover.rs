//! selection_cover: the package paths a path selector is matched with (spec s6).
use checks::{package_cover, Check, Cover, RepoReader};

/// The paths `check`'s package cover stands for, resolved by `checks::package_cover` through `reader` as
/// `package_paths_at` does; `path_selects` matches a selector against the check's cover with them. Empty for a
/// repository or paths cover, which `checks::in_cover` reads from the check itself. A package that cannot be resolved
/// is `Err` with `package_cover`'s text.
pub fn selection_cover(check: &Check, reader: &dyn RepoReader) -> Result<Vec<String>, String> {
    match check.cover {
        Cover::Package(_) => package_cover(check, reader),
        Cover::Repository | Cover::Paths(_) => Ok(Vec::new()),
    }
}
