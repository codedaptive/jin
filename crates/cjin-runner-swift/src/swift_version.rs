pub(crate) fn swift_version(text: &str) -> Option<Vec<(String, String)>> {
    let (_, suffix) = text.lines().find_map(|line| line.split_once("Swift version "))?;
    let version = suffix.trim();
    (!version.is_empty()).then(|| vec![("swift".into(), version.into())])
}

#[cfg(test)]
#[path = "swift_version_tests.rs"]
mod swift_version_tests;
