#[cfg(test)]
#[path = "compiler_tool_tests.rs"]
mod tests;

pub(crate) const IN_PLACE: &[&str] = &["cc", "c++", "clang", "clang++", "ld", "ld64", "xcrun", "ar"];

pub(crate) fn compiler_tool(unseen: &str) -> Option<&str> {
    let program = unseen.strip_suffix(" (Protected)")?;
    let name = std::path::Path::new(program).file_name()?.to_str()?;
    IN_PLACE.contains(&name).then_some(program)
}
