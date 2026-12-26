use cjin_store::{counted, Counted, Observation};

pub(super) fn missing_unread<'a>(
    unread: &[(String, String)],
    readable: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Vec<(String, String)>, String> {
    let mut pairs = unread.to_vec();
    pairs.extend(match counted(readable, output)? {
        Counted::Kept { unread, .. } | Counted::Missing(unread) => unread,
        Counted::Skipped(_) => Vec::new(),
    });
    Ok(pairs)
}
