const MAX_LINES: usize = 50;
const MAX_BYTES: usize = 16_384;

pub fn bound_message(text: &str) -> String {
    let mut start = text.len().saturating_sub(MAX_BYTES);
    while !text.is_char_boundary(start) {
        start += 1;
    }
    if start > 0 && !text[..start].ends_with('\n') {
        if let Some(end) = text[start..].find('\n') {
            start += end + 1;
        }
    }
    if let Some((end, _)) = text[start..].rmatch_indices('\n').nth(MAX_LINES - 1) {
        start += end + 1;
    }
    if start == 0 {
        return text.to_owned();
    }
    let dropped = text[..start].bytes().filter(|&b| b == b'\n').count();
    format!(
        "{} earlier {} ({} {}) not shown\n{}",
        grouped(dropped),
        if dropped == 1 { "line" } else { "lines" },
        grouped(start),
        if start == 1 { "byte" } else { "bytes" },
        &text[start..]
    )
}

fn grouped(count: usize) -> String {
    let mut digits = count.to_string();
    let mut at = digits.len();
    while at > 3 {
        at -= 3;
        digits.insert(at, ',');
    }
    digits
}

#[cfg(test)]
#[path = "bound_message_tests.rs"]
mod bound_message_tests;
