pub(crate) fn linked(entry: &str, folder: bool, target: &str, module: &str) -> bool {
    (!folder && (entry == target || entry == module))
        || entry.ends_with("PackageTests.xctest")
        || entry.ends_with("PackageTests.product")
}

#[cfg(test)]
#[path = "linked_tests.rs"]
mod tests;
