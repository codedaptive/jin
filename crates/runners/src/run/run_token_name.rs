pub(crate) fn run_token_name(pid: u32, random: u128) -> String {
    format!("{pid}-run-token-{random:032x}")
}
