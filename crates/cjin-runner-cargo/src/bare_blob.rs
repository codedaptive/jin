use cjin_rows::blob_id;
use cjin_runner::header_declaration;

pub(super) fn bare_blob(bytes: &[u8]) -> String {
    let Some((start, end)) = header_declaration(bytes) else { return blob_id(bytes) };
    blob_id(&[&bytes[..start], &bytes[end..]].concat())
}
