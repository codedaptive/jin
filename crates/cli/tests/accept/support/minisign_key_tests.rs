use super::MinisignKey;

/// RFC 8032 s7.1 TEST 1's secret key; its public key is d75a9801...f707511a.
pub(super) const RFC8032_SEED: [u8; 32] = [
    0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4, 0x44, 0x49, 0xc5,
    0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
];

/// The public key file for RFC8032_SEED with key id 01..08: the RFC's public key behind "Ed" and the id, in the form
/// the real minisign 0.12 accepted with `minisign -V -p` against a signature it made with that key.
#[test]
fn minisign_key_writes_the_public_key_file_minisign_reads() {
    let key = MinisignKey::new(RFC8032_SEED, [1, 2, 3, 4, 5, 6, 7, 8]);
    let want = "untrusted comment: minisign public key 0807060504030201\n\
                RWQBAgMEBQYHCNdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\n";
    assert_eq!(key.public_file, want);
}
