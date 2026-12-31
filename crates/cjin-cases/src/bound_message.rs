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
    if start == 0 || already_bounded(text) {
        return text.to_owned();
    }
    let dropped = text[..start].bytes().filter(|&b| b == b'\n').count();
    format!("{}\n{}", not_shown(dropped, start), &text[start..])
}

fn already_bounded(text: &str) -> bool {
    let Some((header, tail)) = text.split_once('\n') else { return false };
    if tail.len() > MAX_BYTES || tail.lines().count() > MAX_LINES {
        return false;
    }
    let Some((lines, bytes)) = header.split_once('(') else { return false };
    let count = |field: &str| field.split_once(' ')?.0.replace(',', "").parse::<usize>().ok();
    match (count(lines), count(bytes)) {
        (Some(n), Some(b)) => header == not_shown(n, b),
        _ => false,
    }
}

fn not_shown(lines: usize, bytes: usize) -> String {
    format!(
        "{} earlier {} ({} {}) not shown",
        grouped(lines),
        if lines == 1 { "line" } else { "lines" },
        grouped(bytes),
        if bytes == 1 { "byte" } else { "bytes" },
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
