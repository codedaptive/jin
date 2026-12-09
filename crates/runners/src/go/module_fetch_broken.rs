//! `module_fetch_broken`: go's account of a module fetch that failed for a reason outside the code.
//!
//! No sibling unit tests: `go_verdict_tests.rs` proves a run holding one is `broken`.

/// Whether `after`, the text after go's `module <path>: ` wrapper, says the fetch failed on the way, ignoring
/// case: net/http's `Get "<url>": <error>` is a transport error; `reading <url>: <rest>` is the proxy's answer,
/// broken when `rest` is a 5xx status or no status at all (a transport error while reading). A 4xx status is the
/// proxy answering about the module, and anything else (such as `git ls-remote …`) is not a fetch go reports here.
pub(crate) fn module_fetch_broken(after: &str) -> bool {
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
    !status || bytes[0] == b'5'
}
