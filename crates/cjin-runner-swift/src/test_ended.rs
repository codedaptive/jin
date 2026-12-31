pub(crate) fn test_ended(line: &str) -> bool {
    let line = line.trim();
    if line.starts_with("Test Case '") {
        return [" passed (", " failed (", " skipped"].iter().any(|said| line.contains(said));
    }
    line.contains("Test ") && [" passed after ", " failed after ", " skipped"].iter().any(|said| line.contains(said))
}
