use crate::entries::EntriesError;

/// A path git stored (a link's target), as text. git paths are bytes; one that is not UTF-8 is `EntriesError::NotUtf8Path` with the
/// lossy text, never a lossy entry, so two different paths can never become one key.
pub(crate) fn path_string(bytes: &[u8]) -> Result<String, EntriesError> {
    std::str::from_utf8(bytes).map(str::to_owned).map_err(|_| EntriesError::NotUtf8Path(String::from_utf8_lossy(bytes).into_owned()))
}
