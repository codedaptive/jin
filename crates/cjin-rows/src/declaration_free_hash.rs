pub fn declaration_free_hash(bytes: &[u8]) -> String {
    match crate::header_declaration(bytes) {
        Some(at) => crate::blob_id(&crate::without_declaration(bytes, at)),
        None => crate::blob_id(bytes),
    }
}
