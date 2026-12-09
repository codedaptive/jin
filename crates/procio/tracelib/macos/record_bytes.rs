//! `record_bytes`: one report record as the bytes written for it.

/// `kind`, then each field followed by a NUL byte. Paths cannot hold NUL, so the parser splits on it.
pub(crate) fn record_bytes(kind: u8, fields: &[&[u8]]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(1 + fields.iter().map(|field| field.len() + 1).sum::<usize>());
    bytes.push(kind);
    for field in fields {
        bytes.extend_from_slice(field);
        bytes.push(0);
    }
    bytes
}
