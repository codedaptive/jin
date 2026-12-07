use super::EntriesError;

/// Reads git blobs by id: given blob ids (lowercase hex), their stored bytes in the same order, one per id, or the
/// error that stopped the read. The proof read passes one over `stored_contents`; tests pass one over a map.
pub(crate) type ReadBlobs<'a> = dyn Fn(&[String]) -> Result<Vec<Vec<u8>>, EntriesError> + 'a;
