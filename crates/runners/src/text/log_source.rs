//! `LogSource`: where a `RunLog`'s lines come from.
//!
//! No sibling unit tests: it holds no logic.

use std::path::Path;

/// Where a `RunLog`'s lines come from: the file a run left, or text given whole.
pub(super) enum LogSource<'a> {
    File(&'a Path),
    Text(&'a str),
}
