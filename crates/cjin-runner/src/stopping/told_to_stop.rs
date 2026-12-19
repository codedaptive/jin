pub(crate) const TOLD: &str = "because Jin was told to stop";

pub fn told_to_stop(what: &str) -> String {
    format!("{what} was stopped, with every process it started, {TOLD}; it runs again on the next call.")
}
