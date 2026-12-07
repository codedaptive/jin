//! package_paths_at: a package cover's paths, worked out from the manifests the caller's reader gives.
use checks::{package_cover, Check, Cover, RepoReader};

/// The paths `check`'s package cover resolves to (`checks::package_cover`: the package's folder, its path
/// dependencies' folders and the files at the top), its manifests read through `manifests`; `Ok(None)` for a
/// repository or paths cover, which needs no manifest. The resolver's error (a runner other than cargo, a package it
/// cannot find, a manifest it cannot read) is returned as it is.
pub fn package_paths_at(manifests: &dyn RepoReader, check: &Check) -> Result<Option<Vec<String>>, String> {
    match check.cover {
        Cover::Package(_) => Ok(Some(package_cover(check, manifests)?)),
        Cover::Repository | Cover::Paths(_) => Ok(None),
    }
}
