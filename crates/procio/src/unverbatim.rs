pub fn unverbatim(path: &str) -> String {
    let Some(bare) = path.strip_prefix(r"\??\").or_else(|| path.strip_prefix(r"\\?\")) else {
        return path.to_string();
    };
    match bare.strip_prefix(r"UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => bare.to_string(),
    }
}
