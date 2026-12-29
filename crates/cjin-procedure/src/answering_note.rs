use crate::declaration_free_code::declaration_free_code;
use crate::kept_listings::KeptListing;
use crate::notes_for::notes_for;
use crate::path_of::path_of;
use cjin_cases::FileRoles;
use cjin_repo::{FileStates, Repository};
use cjin_rows::never_equal;
use cjin_runner::RunFault;
use std::path::Path;

pub(crate) fn answering_note(
    notes: &[KeptListing], repo: &dyn Repository, top: &Path, states: &FileStates, source: &str,
) -> Result<Option<Option<FileRoles>>, RunFault> {
    let Some(note) = notes_for(notes, source).next() else { return Ok(None) };
    if !note.why.is_empty() || never_equal(&note.code) {
        return Ok(None);
    }
    let Some(root) = path_of(source) else { return Ok(None) };
    let now = states.code_hash(&[root.to_owned()]);
    if never_equal(&now) {
        return Ok(None);
    }
    match (&note.roles, &note.free) {
        (None, free) => Ok((free.as_ref().unwrap_or(&note.code) == &now).then_some(None)),
        (Some(_), None) => Ok(None),
        (Some(roles), Some(free)) => {
            let hash = declaration_free_code(repo, top, states, root, roles)?;
            Ok((hash == *free).then(|| note.roles.clone()))
        }
    }
}
