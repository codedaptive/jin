use crate::told_to_stop::TOLD;

pub fn refused_by_stop(what: &str) -> String {
    format!("{what} was not started, {TOLD}; it runs again on the next call.")
}
