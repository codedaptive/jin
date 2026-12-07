use super::EntriesError;

/// Reads git blobs by id: given blob ids (lowercase hex), their stored bytes in the same order, one per id, or one
/// error for the whole call. `stored_blobs` builds the one over git's stored contents, which the proof read and
/// `commit_entries` both use; tests pass one over a map.
pub(crate) type ReadBlobs<'a> = dyn Fn(&[String]) -> Result<Vec<Vec<u8>>, EntriesError> + 'a;
