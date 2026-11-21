//! `VersionProbe`: how a runner asks a tool its version.
//!
//! No sibling unit tests: a type alias holds no logic.

use std::ffi::OsString;

/// The program and arguments that ask `tool` its version for a run of `base`, with `inherited` reading Tensile's
/// own environment.
pub(crate) type VersionProbe =
    fn(tool: &str, base: &procio::Cmd, inherited: &dyn Fn(&str) -> Option<OsString>) -> (OsString, Vec<OsString>);
