use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use checks::{Check, MeasureNumber};

use super::{run_measure_with, MeasureRun};
use crate::run::{versions_for, RunOptions, TokenAt, Watch};

#[allow(clippy::too_many_arguments)]
pub(crate) fn measure_and_versions_with(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
    package: Option<&[String]>,
) -> (MeasureRun, BTreeMap<String, String>) {
    let versions = RefCell::new(BTreeMap::new());
    let rerun = options.names.is_empty();
    let run = run_measure_with(
        check, numbers, repo_root, log, scratch, watch, options, package, rerun, TokenAt::Store, &|spec| {
            *versions.borrow_mut() = versions_for(check, &spec.cmd);
            procio::run_logged_measured(spec)
        },
    );
    (run, versions.into_inner())
}
