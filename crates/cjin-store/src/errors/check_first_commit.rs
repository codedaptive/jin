use super::OpenError;
use std::path::Path;

pub fn check_first_commit(path: &Path, name: &str, asked: &str, recorded: Option<&str>) -> Result<Option<String>, OpenError> {
    match recorded {
        None => Ok(Some(asked.into())),
        Some(recorded) if name != asked && recorded != asked => Err(OpenError::NotThisRepository {
            path: path.into(), recorded: recorded.into(), asked: asked.into(),
        }),
        Some(_) => Ok(None),
    }
}

#[cfg(test)]
#[path = "check_first_commit_tests.rs"]
mod tests;
