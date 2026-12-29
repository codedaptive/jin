use crate::git_read_error::git_read_error;
use crate::split::split;
use cjin_cases::{path_within, FileRole, FileRoles};
use cjin_repo::{FileStates, Repository};
use cjin_rows::{declaration_free_hash, ABSENT};
use cjin_runner::RunFault;
use read_regular::{read_regular, PathRead};
use std::path::Path;

pub(crate) fn declaration_free_code(
    repo: &dyn Repository, top: &Path, states: &FileStates, root: &str, roles: &FileRoles,
) -> Result<String, RunFault> {
    let mut inside = FileStates::default();
    let mut ids = Vec::new();
    let mut pending = Vec::new();
    for (path, state) in &states.0 {
        if state == ABSENT || !path_within(root, path) {
            continue;
        }
        let (id, mark) = split(state);
        let value = if id.is_empty() || roles.role_of(path) != Some(FileRole::TestFile) {
            state.clone()
        } else if let PathRead::Bytes { bytes, .. } = read_regular(&top.join(path)) {
            format!("{}{mark}", declaration_free_hash(&bytes))
        } else {
            ids.push(id.to_owned());
            pending.push((path, mark));
            state.clone()
        };
        inside.0.insert(path.clone(), value);
    }
    if !ids.is_empty() {
        let blobs = repo.blobs(top, &ids).map_err(|error| git_read_error("4", error))?;
        for (id, (path, mark)) in ids.iter().zip(pending) {
            if let Some(bytes) = blobs.get(id) {
                inside.0.insert(path.clone(), format!("{}{mark}", declaration_free_hash(bytes)));
            }
        }
    }
    Ok(inside.code_hash(&[root.to_owned()]))
}
