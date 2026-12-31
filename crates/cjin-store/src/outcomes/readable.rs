use crate::Unusable;

pub fn readable<E: std::fmt::Display>(
    lost: bool, output: impl FnOnce() -> Result<Option<String>, E>,
) -> Result<bool, E> {
    if lost {
        return Ok(false);
    }
    match output() {
        Ok(_) => Ok(true),
        Err(e) if Unusable::of(&e.to_string()).is_some() => Err(e),
        Err(_) => Ok(false),
    }
}
