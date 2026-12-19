const MAX_BYTES: usize = 16 * 1024;
const MAX_LINES: usize = 50;

pub(super) fn bounded_text(text: &str) -> String {
    let mut shown = 0;
    for line in text.split_inclusive('\n').rev().take(MAX_LINES) {
        if shown + line.len() > MAX_BYTES {
            break;
        }
        shown += line.len();
    }
    if shown == text.len() {
        return text.to_owned();
    }

    let mut start = text.len() - shown;
    if shown == 0 {
        start = text.len() - MAX_BYTES;
        while !text.is_char_boundary(start) {
            start += 1;
        }
    }
    let (hidden, tail) = text.split_at(start);
    format!(
        "{} earlier lines ({} bytes) not shown\n{tail}",
        grouped(hidden.lines().count()),
        grouped(hidden.len())
    )
}

fn grouped(count: usize) -> String {
    let mut digits = count.to_string();
    for index in (1..digits.len()).rev().skip(2).step_by(3) {
        digits.insert(index, ',');
    }
    digits
}
