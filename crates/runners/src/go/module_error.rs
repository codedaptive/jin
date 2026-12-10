//! `module_error`: the text after a line's leading go module error, `module <path>: ` or the pinned
//! `<path>@<version>: `, which go prints as `<path>@<version> (replaced by <replacement>): ` under a `replace` line.

use super::word::word;

/// The text after `text`'s leading go module error, `module <path>: ` or the pinned `<path>@<version>: `, the path
/// and version not empty and without spaces (a version may end `/go.mod`), and whether it is the pinned form. A pinned
/// head that ends ` (replaced by <replacement>)`, the replacement not empty, is read as the pinned form: the error
/// after it is the replacement's. `module <path>` takes no such suffix, and any other parenthetical is not read.
pub(crate) fn module_error(text: &str) -> Option<(&str, bool)> {
    let (head, after) = text.split_once(": ")?;
    if let Some(path) = head.strip_prefix("module ") {
        return word(path).then_some((after, false));
    }
    let pinned = head
        .strip_suffix(')')
        .and_then(|head| head.split_once(" (replaced by "))
        .filter(|(_, replacement)| !replacement.is_empty())
        .map_or(head, |(pinned, _)| pinned);
    pinned.split_once('@').filter(|(path, version)| word(path) && word(version)).map(|_| (after, true))
}
