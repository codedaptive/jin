use crate::digest::hex_encode;

use super::hmac_sha256;

#[test]
fn hmac_sha256_gives_the_rfc_4231_results() {
    let long_key = [0xaa_u8; 131];
    // Each row: RFC 4231 test case, key, data, HMAC-SHA-256 as the RFC prints it.
    let rows: [(&str, &[u8], &[u8], &str); 4] = [
        ("case 1", &[0x0b_u8; 20], b"Hi There", "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"),
        (
            "case 2",
            b"Jefe",
            b"what do ya want for nothing?",
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
        ),
        (
            "case 6",
            &long_key,
            b"Test Using Larger Than Block-Size Key - Hash Key First",
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54",
        ),
        (
            "case 7",
            &long_key,
            b"This is a test using a larger than block-size key and a larger than block-size data. The key needs to \
              be hashed before being used by the HMAC algorithm.",
            "9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2",
        ),
    ];
    for (case, key, data, want) in rows {
        assert_eq!(hex_encode(&hmac_sha256(key, data)), want, "{case}");
    }
}
