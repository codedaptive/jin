pub fn without_declaration(bytes: &[u8], at: (usize, usize)) -> Vec<u8> {
    [&bytes[..at.0], &bytes[at.1..]].concat()
}
