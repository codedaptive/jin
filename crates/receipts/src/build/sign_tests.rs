use super::sign;

#[test]
fn sign_is_the_hex_hmac_of_the_id_under_the_build_key() {
    // Each row: id, build, `printf '%s' <id> | openssl dgst -sha256 -mac HMAC -macopt hexkey:<build_key hex>`, the key
    // hex being `printf 'ccjin build key v1\0<build>' | shasum -a 256`.
    let rows = [("0123456789abcdef", "abc", "d9f5f17df3de7ba96e7cc6ad94c160f91802abd608b23bb87e6d6de75a02dc08")];
    for (id, build, want) in rows {
        assert_eq!(sign(id, build), want, "{id} {build}");
    }
}
