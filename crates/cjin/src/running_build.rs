use std::sync::OnceLock;

pub(crate) fn running_build() -> Option<String> {
    static BUILD: OnceLock<Option<String>> = OnceLock::new();
    BUILD.get_or_init(|| {
        cjin_rows::jin_build(
            env!("CARGO_PKG_VERSION"), option_env!("CJIN_BUILD"), crate::exe_digest::exe_digest().as_deref(),
        )
    }).clone()
}
