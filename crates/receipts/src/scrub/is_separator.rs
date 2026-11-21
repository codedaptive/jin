/// Whether the byte at `at` separates a name from its value: an `=`, or a `:` that is not half of a `::` path
/// separator (so `tests::auth::login` holds none).
pub(super) fn is_separator(bytes: &[u8], at: usize) -> bool {
    match bytes[at] {
        b'=' => true,
        b':' => bytes.get(at + 1) != Some(&b':') && (at == 0 || bytes[at - 1] != b':'),
        _ => false,
    }
}
