pub fn kept_clause(kept: bool) -> &'static str {
    if kept { "What finished is saved." } else { "What finished is not kept." }
}
