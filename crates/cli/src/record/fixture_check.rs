//! Test fixture for the record module: a check with every optional field empty.
use checks::{Check, Cover, Kind};

/// A `make test` command check at line 1, column 1 of the top `tensile.toml`, covering the whole repository, every
/// other field empty, absent or false.
pub(super) fn check() -> Check {
    Check::new("unit".into(), "tensile.toml".into(), vec!["make".into(), "test".into()], Kind::Command, Cover::Repository)
}
