use crate::told_stop_line::told_stop_line;

pub fn is_told_line(line: &str) -> bool {
    let zero = told_stop_line(0);
    let (head, _) = zero.split_once('0').unwrap_or_default();
    let Some(rest) = line.strip_prefix(head) else { return false };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let Ok(ended) = rest[..digits].parse::<usize>() else { return false };
    line.starts_with(&told_stop_line(ended))
}
