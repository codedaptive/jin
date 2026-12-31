use std::time::Instant;

pub(crate) struct GrepQuery<'a> {
    pub(crate) under: &'a str,
    pub(crate) before: &'a str,
    pub(crate) declares: bool,
    pub(crate) until: Option<Instant>,
}
