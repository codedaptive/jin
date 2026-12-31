use cjin_store::OpenError;

pub(crate) fn chosen_name<D>(short: &str, full: &str, open: impl FnOnce(&str) -> Result<D, OpenError>) -> String {
    if short == full {
        return full.to_string();
    }
    match open(short) {
        Err(OpenError::NotThisRepository { .. }) => full.to_string(),
        _ => short.to_string(),
    }
}
