pub(crate) fn manifest_reason(builds: Option<bool>, file: &str) -> Option<String> {
    match builds {
        Some(true) => Some(format!("its stored result was recorded before its runner read {file}, which changed")),
        None => Some(format!("Jin cannot tell whether its stored result read {file}, which changed")),
        Some(false) => None,
    }
}
