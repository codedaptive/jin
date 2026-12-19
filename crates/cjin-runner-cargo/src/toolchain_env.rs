pub(super) fn toolchain_env(var: impl Fn(&str) -> Option<String>) -> [(String, String); 2] {
    let home = var("HOME").unwrap_or_default();
    [("CARGO_HOME", ".cargo"), ("RUSTUP_HOME", ".rustup")]
        .map(|(key, default)| (key.to_string(), var(key).unwrap_or_else(|| format!("{home}/{default}"))))
}
