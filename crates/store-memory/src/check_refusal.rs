use cjin_store::Unusable;

pub(super) fn check_refusal(first: Option<Unusable>) -> Result<(), String> {
    match first {
        Some(error) => Err(error.to_string()),
        None => Ok(()),
    }
}
