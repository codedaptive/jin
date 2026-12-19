pub(crate) fn package_name(root: &str) -> String {
    if root.is_empty() { "_top".into() } else { root.replace('/', "%") }
}

#[cfg(test)]
#[path = "package_name_tests.rs"]
mod tests;
