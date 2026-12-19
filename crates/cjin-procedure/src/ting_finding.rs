macro_rules! ting_text {
    (reach) => { "Ting cannot yet tell whether the change reaches a zone's public interface." };
    (prefix) => { "Ting: " };
}

pub(crate) fn ting_finding(line: &str) -> bool {
    line == ting_text!(reach) || line.starts_with(ting_text!(prefix))
}
