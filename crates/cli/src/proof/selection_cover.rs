//! selection_cover: the cover set a path selector is matched against (spec s6).
use checks::{package_cover, Check, Cover, RepoReader};
use receipts::check_cover_paths;

use super::pinning_for;

/// The paths `check`'s covered-code hash is taken over: receipts' `check_cover_paths` with `pinning_for`'s files, so
/// its `covers` items, `also`, the file its command starts and its runner's pinning files. `Ok(None)` is the whole
/// repository: no `covers`, or an item `.`. A package cover is first resolved by `checks::package_cover` through
/// `reader`, as `package_paths_at` does; one that cannot be resolved is `Err` with `package_cover`'s text.
pub fn selection_cover(check: &Check, reader: &dyn RepoReader) -> Result<Option<Vec<String>>, String> {
    let pinning = pinning_for(check);
    match &check.cover {
        Cover::Package(_) => {
            let package = package_cover(check, reader)?;
            Ok(check_cover_paths(&Check { cover: Cover::Paths(package), ..check.clone() }, &pinning))
        }
        Cover::Repository | Cover::Paths(_) => Ok(check_cover_paths(check, &pinning)),
    }
}
