pub(crate) fn jin_version() -> String {
    format!("{} ({})", env!("CARGO_PKG_VERSION"), option_env!("CJIN_BUILD").unwrap_or("dev"))
}
