//! `module_fetch_broken`: go's account of a module fetch that failed for a reason outside the code.
//!
//! No sibling unit tests: `go_verdict_tests.rs` proves a run holding one is `broken`.

/// Whether `after`, the text after go's innermost module error (`module <path>: `, `<path>@<version>: ` or its
/// `<path>@<version> (replaced by <replacement>): ` head), says the fetch failed, ignoring case: net/http's
/// `Get "<url>": <error>` is a transport error; `reading <url>: <rest>`
/// is broken when `rest` starts with no 3-digit status (a transport error while reading) or with any status but
/// `404` and `410`, which go reads as "not there". Those two are the code's only when `absent_is_code`: on a pinned
/// version's module error (`<path>@<version>: `, replaced or not) or one under go's
/// `cannot find module providing package <pkg>: `, outside the checksum database and a toolchain's
/// `download go<version>: `. After any other plain `module <path>: ` they
/// are any other failed lookup, and in the checksum database go asks only about a module it has already fetched, so
/// both are broken, as for a toolchain go could not download. Anything else is not a fetch this rule reads.
pub(crate) fn module_fetch_broken(after: &str, absent_is_code: bool) -> bool {
    let lower = after.to_lowercase();
    if lower.starts_with("get \"") {
        return true;
    }
    // A proxy URL holds no ": ", so the first one ends it.
    let Some((_, rest)) = lower.strip_prefix("reading ").and_then(|reading| reading.split_once(": ")) else {
        return false;
    };
    let bytes = rest.as_bytes();
    let status = bytes.len() >= 3
        && bytes[..3].iter().all(u8::is_ascii_digit)
        && bytes.get(3).is_none_or(|&next| next == b' ');
    let not_there = status && matches!(&rest[..3], "404" | "410");
    !(absent_is_code && not_there)
}
