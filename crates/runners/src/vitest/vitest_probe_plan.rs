//! `vitest_probe_plan`: whether the vitest a run starts is asked its version or recorded unreadable.

use procio::Cmd;

use super::vitest_probe_form::vitest_probe_form;
use crate::runner::ProbePlan;

/// How `tool` is treated for a run of `base`: `Unreadable` for vitest when `vitest_probe_form` gives no form for the
/// run (`node scripts/test.js run`, `sh -c …`, `make test`), since Jin cannot tell which vitest runs and never asks
/// one from PATH in its place; else `Ask`. No lock pins vitest here, so the root file reader (`_read_root_file`) is
/// not needed.
pub(crate) fn vitest_probe_plan(
    tool: &str,
    base: &Cmd,
    _read_root_file: &dyn Fn(&str) -> Option<String>,
) -> ProbePlan {
    if tool == "vitest" && vitest_probe_form(base).is_none() {
        return ProbePlan::Unreadable;
    }
    ProbePlan::Ask
}
