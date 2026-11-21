use super::blake2b512::blake2b512;

const ZEROS_128: &str = "865939e120e6805438478841afb739ae4250cf372653078a065cdcfffca4caf7\
                         98e6d462b65d658fc165782640eded70963449ae1500fb0f24981d7727e22c41";

const ZEROS_129: &str = "a60edba343e7a6933c14d203d2e535f35e6deb6c8a4f8e624c1a6f6e26128604\
                         47cb4c37e5aa11bcf03b7c3eea7228eb8b998f922794f2d1b8f2dc63f03bd3fa";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// RFC 7693 Appendix A ("abc") and the published empty-input digest; 128 and 129 bytes of zeros check the edge of a
/// block (a full last block, then one byte into a second), against digests from Python's hashlib.blake2b.
#[test]
fn blake2b512_matches_the_published_digests() {
    let zeros = [0u8; 129];
    let rows: [(&str, &[u8], &str); 4] = [
        (
            "abc",
            b"abc",
            "ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d1\
             7d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923",
        ),
        (
            "empty",
            b"",
            "786a02f742015903c6c6fd852552d272912f4740e15847618a86e217f71f5419\
             d25e1031afee585313896444934eb04b903a685b1448b755d56f701afe9be2ce",
        ),
        ("128 zeros", &zeros[..128], ZEROS_128),
        ("129 zeros", &zeros[..], ZEROS_129),
    ];
    for (name, input, want) in rows {
        assert_eq!(hex(&blake2b512(input)), want, "{name}");
    }
}
