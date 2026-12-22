pub(crate) fn manifest_folder(file: &str) -> Option<String> {
    match file {
        "Cargo.toml" | ".cargo/config.toml" | ".cargo/config" => Some(".".to_string()),
        _ => file.strip_suffix("/Cargo.toml")
            .or_else(|| file.strip_suffix("/.cargo/config.toml"))
            .or_else(|| file.strip_suffix("/.cargo/config"))
            .map(str::to_string),
    }
}
