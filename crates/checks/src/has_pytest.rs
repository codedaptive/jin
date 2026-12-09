//! `has_pytest`: whether the top of the repository has pytest configuration.

use toml::de::DeTable;

use crate::proposal_text::{PROPOSAL_FIX, PROPOSAL_READER};
use crate::read_repo_file::read_repo_file;
use crate::read_toml_file::read_toml_file;
use crate::{CoverError, EntryKind, RepoReader};

/// The INI files that can hold pytest configuration, each with the section header that marks it.
const INI_MARKERS: [(&str, &str); 2] = [("setup.cfg", "[tool:pytest]"), ("tox.ini", "[pytest]")];

/// Whether the top of the repository (folder `.`) has pytest configuration; only the top is looked at. Any one of
/// these is enough: a `pyproject.toml` whose `[tool.pytest.ini_options]` is a table, a file `pytest.ini`, a file
/// `conftest.py`, a file `setup.cfg` with a line that is `[tool:pytest]` once trimmed, or a file `tox.ini` with a line
/// that is `[pytest]` once trimmed. Only entries that are files count; `setup.cfg` and `tox.ini` are INI, read as
/// text and never parsed as TOML.
///
/// A `pyproject.toml` that is there is always read first, so one that is a link or a submodule, not UTF-8 or not
/// valid TOML is unresolved even when another marker is there. The reader failing to list the top is a read failure
/// carrying the reader's text as it is; failing to read `setup.cfg` or `tox.ini` is `read_repo_file`'s read failure,
/// naming the file.
pub(crate) fn has_pytest(reader: &dyn RepoReader) -> Result<bool, CoverError> {
    if read_toml_file(reader, ".", "pyproject.toml", PROPOSAL_READER, PROPOSAL_FIX, has_ini_options)? == Some(true) {
        return Ok(true);
    }
    let listing = reader.list_folder(".").map_err(CoverError::read_failure)?;
    let is_file = |name: &str| listing.iter().any(|entry| entry.name == name && entry.kind == EntryKind::File);
    if is_file("pytest.ini") || is_file("conftest.py") {
        return Ok(true);
    }
    for (name, header) in INI_MARKERS {
        if is_file(name) && has_line(reader, name, header)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_ini_options(pyproject: &DeTable<'_>) -> bool {
    let pytest = pyproject.get("tool").and_then(|tool| tool.get_ref().get("pytest"));
    pytest.and_then(|pytest| pytest.get_ref().get("ini_options")).is_some_and(|options| options.get_ref().is_table())
}

/// Whether the file `name` at the top has a line that is `header` once trimmed.
fn has_line(reader: &dyn RepoReader, name: &str, header: &str) -> Result<bool, CoverError> {
    Ok(String::from_utf8_lossy(&read_repo_file(reader, name)?).lines().any(|line| line.trim() == header))
}

#[cfg(test)]
#[path = "has_pytest_tests.rs"]
mod has_pytest_tests;
