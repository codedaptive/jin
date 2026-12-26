use cjin_store::{counted, Counted, MissingHistory};

pub(super) fn missing_unread(
    history: &MissingHistory,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Vec<(String, String)>, String> {
    let mut pairs = history.unread.clone();
    pairs.extend(match counted(&history.readable, output)? {
        Counted::Kept { unread, .. } | Counted::Missing(unread) => unread,
        Counted::Skipped(_) => Vec::new(),
    });
    Ok(pairs)
}
