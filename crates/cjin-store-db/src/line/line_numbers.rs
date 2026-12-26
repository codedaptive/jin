pub(super) fn line_numbers<'a>(name: &str, files: impl IntoIterator<Item = &'a str>) -> Vec<u32> {
    let mut numbers: Vec<u32> = files.into_iter().filter_map(|file| line_number(name, file)).collect();
    numbers.sort_unstable();
    numbers
}

fn line_number(name: &str, file: &str) -> Option<u32> {
    match file.strip_prefix(name)?.strip_suffix(".db")? {
        "" => Some(1),
        rest => rest.strip_prefix('.').filter(|digits| digits.starts_with(|c| matches!(c, '1'..='9')))?
            .parse().ok().filter(|number| (2..u32::MAX).contains(number)),
    }
}

#[cfg(test)]
#[path = "line_numbers_tests.rs"]
mod tests;
