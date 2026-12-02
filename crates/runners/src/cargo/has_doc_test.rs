/// Whether the Rust source `source` may hold a doc test. A target-flag `cargo test` run (`--lib`, `--test`) runs no doc
/// tests, so a reach run of a package that has one would run less than its whole run (S-122); the caller then runs the
/// check whole. A false "yes" only costs a whole run, never a test left out, so every doubt answers yes. Yes when:
/// - a `///` or `//!` line opens a fenced code block (```` ``` ```` or `~~~`, after the doc marker and spaces) whose
///   info string's words, split on `,` and spaces, include neither `text` nor `ignore`. Any other info string counts,
///   `no_run` (it still compiles) and a language rustdoc would skip alike. The fence that closes a block is not an
///   opening: a block's open or closed state is kept from line to line of one doc comment and reset where the comment
///   ends (a line that is not a doc line, or a switch between `///` and `//!`);
/// - a `///` or `//!` line outside a fenced block has, after the marker and its one optional space, four or more spaces
///   or a tab before its text: markdown reads it as an indented code block, which rustdoc runs. A list item's
///   continuation line looks the same and counts too;
/// - any line holds a `#[doc` or `#![doc` attribute, or `doc =` (a doc set through `#[cfg_attr(.., doc = ..)]`): its
///   text (a literal, `include_str!` of a README) is not read here, so it counts whatever it holds;
/// - any line holds `#[path`, `path =` (a path set through `#[cfg_attr(.., path = ..)]`) or `include!(`: the module
///   or code it brings in is in a file the caller may not read, so it counts whatever that file holds;
/// - the source has a `/**` (not `/***`) or `/*!` block doc comment, fenced or not: its lines are not read here.
///
/// `////`, `//` and plain `/* */` comments are not doc comments.
pub(crate) fn has_doc_test(source: &str) -> bool {
    let unread = ["#[doc", "#![doc", "doc =", "#[path", "path =", "include!("];
    if unread.iter().any(|text| source.contains(text)) || has_block_doc(source) {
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
