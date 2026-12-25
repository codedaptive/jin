use super::{chosen_name, repo_folder_name};
use ccsrv_db::OpenMode;
use std::path::Path;

pub(crate) fn repo_name(state_folder: &Path, id: &str) -> String {
    chosen_name(repo_folder_name(id, cfg!(windows)), id, |name| {
        cjin_store_db::open_store(state_folder, name, id, OpenMode::ReadOnly)
    })
}
