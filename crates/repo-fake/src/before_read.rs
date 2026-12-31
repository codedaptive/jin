pub(crate) fn before_read() -> Result<(), String> {
    if cjin_runner::stop_requested() {
        return Err(cjin_runner::told_to_stop("a git read"));
    }
    Ok(())
}
