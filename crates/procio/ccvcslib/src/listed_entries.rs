//! `listed_entries`: the entries of a NUL-separated `ls-files` listing.

/// Splits `text` on NUL, in order and spelled as listed, leaving out empty entries and the whole working
/// directory (`.` or `./`), which a `--directory` listing prints when everything under it is one entry.
pub(crate) fn listed_entries(text: &str) -> Vec<String> {
    text.split('\0').filter(|entry| !matches!(*entry, "" | "." | "./")).map(str::to_string).collect()
}
