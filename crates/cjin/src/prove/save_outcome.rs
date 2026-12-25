use super::save_lost::save_lost;

pub(super) fn save_outcome(
    unusable: Option<String>,
    save: impl FnOnce() -> Result<(), String>,
) -> Option<String> {
    if let Some(reason) = unusable {
        return Some(save_lost(&reason));
    }
    match save() {
        Ok(()) => None,
        Err(error) => Some(save_lost(&error)),
    }
}

#[cfg(test)]
#[path = "save_outcome_tests.rs"]
mod tests;
