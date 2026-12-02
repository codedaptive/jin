//! `reach_unplaced`: the files pytest reads by name.
//!
//! No sibling unit tests: a constant table, read through the registry by `reach/reach_unplaced_tests.rs`.

/// The files pytest itself reads by name, with no import naming them, so a change to one sends a reach run whole:
/// `conftest.py` (pytest docs, "conftest.py: local per-directory plugins": loaded by pytest itself), and `pytest.ini`,
/// `.pytest.ini`, `pyproject.toml`, `tox.ini` and `setup.cfg` (pytest docs, "Configuration file formats").
pub(crate) const fn reach_unplaced() -> &'static [&'static str] {
    &["conftest.py", "pytest.ini", ".pytest.ini", "pyproject.toml", "tox.ini", "setup.cfg"]
}
