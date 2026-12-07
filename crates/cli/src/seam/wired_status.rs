//! wired_status: what `ccjin status` answers through the checks, receipts and runners crates (spec s8).
use super::{wired_status_with, SeamError, StatusSeams};
use crate::args::StatusArgs;
use crate::report::CheckReport;
use std::path::Path;

/// `wired_status_with` for `folder` under `args`, reading the folder, the covered code and the tool versions through
/// the runners crate itself.
pub(crate) fn wired_status(folder: &Path, args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
    let seams = StatusSeams {
        read_folder: &runners::read_folder,
        covered_code_in: &runners::covered_code_in,
        tool_versions: &runners::tool_versions,
    };
    wired_status_with(folder, args, &seams)
}
