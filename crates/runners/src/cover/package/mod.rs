//! `covers = "package"` for cargo (spec s8, choice 3): the test package, its local path dependencies followed
//! through, and the files at the top of the repository other than `.md` files, read from the folder's entries.

mod find_package;
mod join_path;
mod package_cover;
mod path_dependencies;
mod read_manifest;

#[cfg(test)]
mod find_package_tests;
#[cfg(test)]
mod join_path_tests;
#[cfg(test)]
mod package_cover_tests;
#[cfg(test)]
mod path_dependencies_tests;
#[cfg(test)]
mod read_manifest_tests;

pub(crate) use package_cover::package_cover;
