pub fn cut_text(what: &str) -> String {
    format!("{what} {}. Give a larger --within, or none.", crate::BOUND_STOP)
}
