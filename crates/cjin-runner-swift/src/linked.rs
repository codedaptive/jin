pub(crate) fn linked(entry: &str, folder: bool, names: &[String]) -> bool {
    (!folder && names.iter().any(|n| n == entry))
        || entry.ends_with("PackageTests.xctest")
        || entry.ends_with("PackageTests.product")
}

#[cfg(test)]
#[path = "linked_tests.rs"]
mod tests;
