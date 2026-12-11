use super::caller_env_hash;

type Row = (&'static str, Option<&'static [u8]>, Option<&'static str>);

#[test]
fn caller_env_hash_is_16_hex_of_the_value_or_none_when_unset() {
    // Each row: case, the variable's value, what the receipt records. The hashes are the published SHA-256 digests'
    // first 16 digits.
    let rows: [Row; 3] = [
        ("set", Some(b"abc"), Some("ba7816bf8f01cfea")),
        ("set and empty", Some(b""), Some("e3b0c44298fc1c14")),
        ("unset", None, None),
    ];
    for (case, value, want) in rows {
        assert_eq!(caller_env_hash(value).as_deref(), want, "{case}");
    }
}
