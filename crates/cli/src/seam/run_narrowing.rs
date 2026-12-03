//! run_narrowing: which receipts may answer one check of `ccjin run` (spec s7, s8; D-jin-signing-skip, cli row).
use super::outside_entries::outside_entries;
use crate::args::RunArgs;
use crate::build_id::this_build;
use checks::Check;
use receipts::{Here, Narrowing};
use std::path::Path;

/// The narrowing `ccjin run` asks `check` under, in the repository at `top`, with `args`. Only receipts this build
/// made and validly signed count, so a rebuild runs each check once before it answers from a receipt again. By
/// default a receipt counts only where it was made on this machine's platform with the versions `runners::tool_versions`
/// reads now for the check's tools; under `--anywhere` (`here` `None`) any platform and tools count and no version is
/// asked. The run always looks at the check's outside inputs (`runners::outside_state`, in its declared order), so a
/// receipt made under other outside state does not answer; `--flaky-ok` is `flaky_ok`. An outside input that cannot be
/// read is the error, naming it, and the check is broken.
pub(super) fn run_narrowing(check: &Check, top: &Path, args: &RunArgs) -> Result<Narrowing, String> {
    let outside = outside_entries(runners::outside_state(check, top)?);
    let here = (!args.anywhere)
        .then(|| Here { platform: receipts::current_platform(), tools: runners::tool_versions(check, top) });
    Ok(Narrowing {
        here,
        build: Some(this_build().to_owned()),
        outside: Some(outside),
        flaky_ok: args.flaky_ok,
        ..Default::default()
    })
}
