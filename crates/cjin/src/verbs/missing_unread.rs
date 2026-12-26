use super::live_counted::live_counted;
use cjin_store::{Counted, MissingHistory};

pub(super) fn missing_unread(
    history: &MissingHistory,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Vec<(String, String)>, String> {
    let mut pairs = history.unread.clone();
    let (Counted::Kept { unread, .. } | Counted::Missing(unread)) = live_counted(&history.readable, output)?;
    pairs.extend(unread);
    Ok(pairs)
}
