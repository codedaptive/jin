//! `VersionProbe`: how a runner asks a tool its version.
//!
//! No sibling unit tests: a type alias holds no logic.

use std::ffi::OsString;

/// The program and arguments that ask `tool` its version for a run of `base`, with `inherited` reading Jin's
/// own environment; None when the probe has no way to ask that tool for this run, so the tool is `(unreadable)`.
pub(crate) type VersionProbe = fn(
    tool: &str,
    base: &procio::Cmd,
    inherited: &dyn Fn(&str) -> Option<OsString>,
) -> Option<(OsString, Vec<OsString>)>;
