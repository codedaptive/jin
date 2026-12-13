use super::has_path_attribute::has_path_attribute;

pub(crate) fn has_doc_test(source: &str) -> bool {
    let unread = ["#[doc", "#![doc", "doc =", "include!("];
    if unread.iter().any(|text| source.contains(text)) || has_path_attribute(source) || has_block_doc(source) {
        return true;
    }
    let mut marker: Option<&str> = None;
    let mut open: Option<&str> = None;
    for line in source.lines() {
        let Some((line_marker, text)) = doc_line(line.trim_start()) else {
            (marker, open) = (None, None);
            continue;
        };
        if marker != Some(line_marker) {
            (marker, open) = (Some(line_marker), None);
        }
        if open.is_none() && is_indented_code(text.strip_prefix(' ').unwrap_or(text)) {
            return true;
        }
        let text = text.trim_start();
        let Some(fence) = ["```", "~~~"].into_iter().find(|fence| text.starts_with(fence)) else { continue };
        match open {
            Some(opened) if opened == fence => open = None,
            Some(_) => {}
            None if runs(text.trim_start_matches(&fence[..1])) => return true,
            None => open = Some(fence),
        }
    }
    false
}

/// Whether `source` has a block doc comment: `/*!`, or `/**` not followed by a third `*` (`/***` opens a plain one).
fn has_block_doc(source: &str) -> bool {
    source.contains("/*!") || source.match_indices("/**").any(|(at, _)| !source[at + 3..].starts_with('*'))
}

/// The doc marker of `line` (start trimmed) and the text after it, or None for a line that is not a doc comment.
fn doc_line(line: &str) -> Option<(&'static str, &str)> {
    if line.starts_with("////") {
        return None;
    }
    ["///", "//!"].into_iter().find_map(|marker| Some((marker, line.strip_prefix(marker)?)))
}

/// Whether a doc line's text, after its one optional space, is markdown's indented code: four spaces or a tab, then
/// text. A line of only spaces is a blank line, not code.
fn is_indented_code(text: &str) -> bool {
    (text.starts_with("    ") || text.starts_with('\t')) && !text.trim().is_empty()
}

/// Whether a code block with info string `info` is run as a doc test: none of its words is `text` or `ignore`.
fn runs(info: &str) -> bool {
    !info.split(|c: char| c == ',' || c.is_whitespace()).any(|word| word == "text" || word == "ignore")
}
