use std::sync::OnceLock;

pub(super) static RUSTC_ANSWER: OnceLock<String> = OnceLock::new();
