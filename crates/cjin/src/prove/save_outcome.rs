use super::save_lost::save_lost;

pub(super) fn save_outcome(
    unusable: Option<String>,
    save: impl FnOnce() -> Result<(), String>,
    refuse: impl Fn(&str) -> Option<String>,
) -> Result<Option<String>, String> {
    if let Some(reason) = unusable {
        return Ok(Some(save_lost(&reason)));
    }
    match save() {
        Ok(()) => Ok(None),
        Err(error) => match refuse(&error) {
            Some(refusal) => Err(refusal),
            None => Ok(Some(save_lost(&error))),
        },
    }
}

#[cfg(test)]
#[path = "save_outcome_tests.rs"]
mod tests;
