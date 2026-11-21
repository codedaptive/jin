//! `testing_name`: the test one Swift Testing line names.
//!
//! No sibling unit tests: `read_tests_tests.rs` reads every line shape it handles (display names with and
//! without `aka`, row counts, glyphs of macOS and Linux, lines that name no test) through `read_tests`.

/// The test a Swift Testing line is about, and the rest of the line from its verb (`started.`, `passed after ...`,
/// `failed after ...`, `skipped...`, `recorded an issue ...`). The line starts with one non-ASCII glyph (an SF
/// Symbol on macOS, `◇ ✔ ✘ ↪` and the like elsewhere) and spaces, then `Test ` and the name: a quoted display name
/// `"..."`, which with a following ` (aka 'fn()')` is named `fn()`, the name `--filter` matches, and without one
/// keeps its quotes; else the function's name up to the next space. A following ` with N test case(s)` (a
/// function with argument rows) is dropped. None for any other line: `Test run ...`, `Test case passing ...` (an
/// argument row), `Suite ...`, and the detail lines under an issue.
pub fn testing_name(line: &str) -> Option<(String, &str)> {
    let mut chars = line.chars();
    if chars.next()?.is_ascii() {
        return None;
    }
    let text = chars.as_str().trim_start().strip_prefix("Test ")?;
    if text.starts_with("run ") || text.starts_with("case ") {
        return None;
    }
    let (name, rest) = match text.strip_prefix('"') {
        Some(quoted) => display_name(quoted)?,
        None => text.split_once(' ').map(|(name, rest)| (name.to_string(), rest))?,
    };
    Some((name, without_case_count(rest)))
}

/// After a display name's opening quote: the name as `--filter` knows it (the `aka` function, else the quoted
/// display name) and the text after it.
fn display_name(quoted: &str) -> Option<(String, &str)> {
    let (display, rest) = quoted.split_once("\" ")?;
    match rest.strip_prefix("(aka '").and_then(|aka| aka.split_once("') ")) {
        Some((function, rest)) => Some((function.to_string(), rest)),
        None => Some((format!("\"{display}\""), rest)),
    }
}

/// `rest` without a leading `with N test case(s) `.
fn without_case_count(rest: &str) -> &str {
    let Some((count, after)) = rest.strip_prefix("with ").and_then(|with| with.split_once(' ')) else {
        return rest;
    };
    let counted = after.strip_prefix("test cases ").or_else(|| after.strip_prefix("test case "));
    match counted {
        Some(after) if count.bytes().all(|b| b.is_ascii_digit()) => after,
        _ => rest,
    }
}
