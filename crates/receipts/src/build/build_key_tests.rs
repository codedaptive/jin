use crate::digest::hex_encode;

use super::build_key;

#[test]
fn build_key_is_the_prefixed_sha256_of_the_build() {
    // Each row: build, `printf 'ccjin build key v1\0<build>' | shasum -a 256`.
    let rows = [
        ("abc", "ad92dc0603979a409f5ffe0ec88c52c0a37eabdbf47506694afcc63885c03140"),
        ("", "1c36f86890d43f378264e2e5b1fe8513ec5fde03562b903688f28cc04cd06954"),
    ];
    for (build, want) in rows {
        assert_eq!(hex_encode(&build_key(build)), want, "{build:?}");
    }
}
