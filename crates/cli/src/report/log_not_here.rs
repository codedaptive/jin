pub fn log_not_here(id: &str) -> String {
    format!(
        "the log of receipt {id} is not on this machine: a log stays in the store of the machine that ran the check"
    )
}
