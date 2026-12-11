//! run_narrowing: which receipts may answer one check of `ccjin run` (spec s7, s8; D-jin-signing-skip, cli row).
use crate::args::RunArgs;
use crate::build_id::this_build;
use checks::Check;
use receipts::{Here, Narrowing, OutsideEntry};
use std::collections::BTreeMap;
use std::path::Path;

pub(super) fn run_narrowing(
    check: &Check,
    top: &Path,
    args: &RunArgs,
    outside: Vec<OutsideEntry>,
    caller_env: BTreeMap<String, Option<String>>,
) -> Narrowing {
    let here = (!args.anywhere)
        .then(|| Here { platform: receipts::current_platform(), tools: runners::tool_versions(check, top) });
    Narrowing {
        here,
        build: Some(this_build().to_owned()),
        outside: Some(outside),
        caller_env: (!args.anywhere).then_some(caller_env),
        flaky_ok: args.flaky_ok,
        ..Default::default()
    }
}
