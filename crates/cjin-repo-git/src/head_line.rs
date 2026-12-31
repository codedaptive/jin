pub(crate) fn head_line(lines: &[String]) -> Option<String> {
    let id = lines.first()?.trim();
    (!id.is_empty()).then(|| id.to_owned())
}

#[cfg(test)]
#[path = "head_line_tests.rs"]
mod tests;
