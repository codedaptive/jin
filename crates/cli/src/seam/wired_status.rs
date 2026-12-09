//! wired_status: what `ccjin status` answers through the checks, receipts and runners crates (spec s8).
use super::{wired_status_with, SeamError, StatusSeams};
use crate::args::StatusArgs;
use crate::report::CheckReport;
use std::path::Path;

/// `wired_status_with` for `folder` under `args`, reading the folder and the tool versions through the runners crate
/// itself and digesting entries with `receipts::entry_digest`.
pub(crate) fn wired_status(folder: &Path, args: &StatusArgs) -> Result<Vec<CheckReport>, SeamError> {
    let seams = StatusSeams {
        read_folder: &runners::read_folder_typed,
        entry_digest: &receipts::entry_digest,
        tool_versions: &runners::tool_versions,
    };
    wired_status_with(folder, args, &seams)
}
