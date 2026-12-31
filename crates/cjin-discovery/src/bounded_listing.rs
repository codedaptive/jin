use cjin_cases::{bound_message, ToolFault};

pub(crate) fn bounded_listing(text: &str) -> String {
    let (code, text) = match text.get(..2) {
        Some("1:" | "3:" | "4:") => text.split_at(2),
        _ => ("", text),
    };
    if ToolFault::from_text(text).is_some() {
        let body = text.strip_suffix('\n').unwrap_or(text);
        return match body.rfind('\n') {
            Some(at) => format!("{code}{}{}", bound_message(&text[..at]), &text[at..]),
            None => format!("{code}{text}"),
        };
    }
    format!("{code}{}", bound_message(text))
}
