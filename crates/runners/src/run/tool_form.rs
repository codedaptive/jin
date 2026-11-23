//! `tool_form`: the version probe and parse for a tool whose version is not asked `<tool> --version`.
//!
//! The table `FORMS` holds one row per such tool, matched by exact name, whichever runner the check uses, so a later
//! tool is one row. go is the first: it has no `--version` flag (`go --version` exits 2), so it is asked `go version`
//! and its version read from `go version go1.x.y os/arch`.

use crate::go::{go_version_probe, parse_go_version};
use crate::runner::VersionProbe;

/// Reads the version from what a tool's probe printed; None when it holds none.
type Parse = fn(&str) -> Option<String>;

/// One row per tool: its exact name, the probe that asks its version, and the parse that reads the version from
/// what the probe printed.
const FORMS: &[(&str, VersionProbe, Parse)] = &[("go", go_version_probe, parse_go_version)];

/// The probe and parse of `tool`'s row in `FORMS`; None for a tool with no row.
pub(crate) fn tool_form(tool: &str) -> Option<(VersionProbe, Parse)> {
    FORMS.iter().find(|(name, _, _)| *name == tool).map(|&(_, probe, parse)| (probe, parse))
}
