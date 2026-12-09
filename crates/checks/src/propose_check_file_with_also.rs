//! `propose_check_file_with_also`: a `jin.toml` proposed for a repository's top, from the shapes found there, with
//! each check's `also` paths.

use std::collections::BTreeMap;

use crate::cargo_packages::cargo_packages;
use crate::has_pytest::has_pytest;
use crate::render_check_file::render_check_file;
use crate::{CoverError, Proposal, RepoReader, Shape};

/// A check file for the top of the repository `reader` reads, from the shapes found there, in this order:
///
/// - `Shape::CargoWorkspace` when the top has a `Cargo.toml`: its own `[package]` and its workspace members minus
///   `exclude` (globs resolved through `reader`), sorted by name; no other `Cargo.toml` is read. Each package gets a
///   `<name>-unit` check running its library and binary tests when it has either target, and a
///   `<name>-integration` check running only its `tests/` targets when it has one; both cover the package.
/// - `Shape::Pytest` when the top has pytest configuration (`pyproject.toml` `[tool.pytest.ini_options]`,
///   `pytest.ini`, `setup.cfg` `[tool:pytest]`, `tox.ini` `[pytest]` or `conftest.py`): one check `pytest` running
///   `pytest`, covering the whole repository.
///
/// `also` maps a check id to the repository-relative paths written as that check's `also`, in the order given. A path
/// `is_cover_glob` or `is_never_covered` names is left out, since `also` refuses both; cli's init leaves both out
/// before it calls this, with a note naming the glob-free folder to add for a glob path. A check with no entry, or
/// none left, gets no `also` line, and an id no proposed check has is ignored.
///
/// `Proposal::File` holds the shapes found and the whole text, every check of each shape in one file.
/// `Proposal::NoShape` says in one line what was looked for when neither is there.
///
/// The reader failing to list a folder or read a file is a read failure (`CoverError::is_read_failure`). A
/// `Cargo.toml` read here, or the top `pyproject.toml`, that is a link or submodule, not UTF-8 or not valid TOML, a
/// member without a `Cargo.toml` or outside the repository, or a package without a name that keeps Cargo's
/// package-name rule is unresolved, naming the file or member and the fix.
pub fn propose_check_file_with_also(
    reader: &dyn RepoReader,
    also: &BTreeMap<String, Vec<String>>,
) -> Result<Proposal, CoverError> {
    let packages = cargo_packages(reader)?;
    let pytest = has_pytest(reader)?;
    let found = [(packages.is_some(), Shape::CargoWorkspace), (pytest, Shape::Pytest)];
    let shapes: Vec<Shape> = found.into_iter().filter(|(is_there, _)| *is_there).map(|(_, shape)| shape).collect();
    if shapes.is_empty() {
        return Ok(Proposal::NoShape {
            why: "no Cargo.toml and no pytest configuration (pyproject.toml [tool.pytest.ini_options], pytest.ini, \
                  setup.cfg [tool:pytest], tox.ini [pytest] or conftest.py) at the top of the repository"
                .to_owned(),
        });
    }
    Ok(Proposal::File { shapes, text: render_check_file(&packages.unwrap_or_default(), pytest, also) })
}

#[cfg(test)]
#[path = "propose_check_file_with_also_cargo_tests.rs"]
mod propose_check_file_with_also_cargo_tests;
#[cfg(test)]
#[path = "propose_check_file_with_also_shapes_tests.rs"]
mod propose_check_file_with_also_shapes_tests;
#[cfg(test)]
#[path = "propose_check_file_with_also_tests.rs"]
mod propose_check_file_with_also_tests;
#[cfg(test)]
#[path = "propose_check_file_with_also_writes_tests.rs"]
mod propose_check_file_with_also_writes_tests;
