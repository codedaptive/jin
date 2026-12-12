pub(crate) const RUN_TOKEN_INFIX: &str = "-run-token-";

pub fn run_token_name(pid: u32, random: u128) -> String {
    format!("{pid}{RUN_TOKEN_INFIX}{random:032x}")
}
