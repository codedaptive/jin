/// Whether `text` is a source place with a column, `<file>:<line>:<col>` (`File.swift:7:53`,
/// `/src/Lib.swift:4:43`), as the compiler and Swift Testing print one. XCTest's `<file>:<line>` has no column.
pub(crate) fn is_place(text: &str) -> bool {
    let mut parts = text.rsplitn(3, ':');
    let number = |part: Option<&str>| part.is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    number(parts.next()) && number(parts.next()) && parts.next().is_some_and(|file| !file.is_empty())
}
