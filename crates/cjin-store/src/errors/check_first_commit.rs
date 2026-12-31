use super::OpenError;
use crate::FirstCommit;
use std::path::Path;

pub fn check_first_commit(path: &Path, name: &str, asked: &str, recorded: &FirstCommit) -> Result<Option<String>, OpenError> {
    let refuse = |recorded| Err(OpenError::NotThisRepository { path: path.into(), recorded, asked: asked.into() });
    match recorded {
        FirstCommit::None => Ok(Some(asked.into())),
        _ if name == asked => Ok(None),
        FirstCommit::Id(id) if id == asked => Ok(None),
        FirstCommit::Id(id) => refuse(id.clone()),
        FirstCommit::Unreadable(reason) => refuse(format!("Jin cannot identify ({reason})")),
    }
}

#[cfg(test)]
#[path = "check_first_commit_tests.rs"]
mod tests;
