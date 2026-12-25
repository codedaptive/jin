pub fn run_listing(cmd: &procio::Cmd, reason: &str) -> Result<String, String> {
    let what = std::iter::once(&cmd.program).chain(&cmd.args)
        .map(|part| part.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ");
    crate::run_bounded(cmd)?.listing_output(&what, reason)
}
