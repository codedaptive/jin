// codechi:test zut
use super::members_of;
use cjin_rows::program_hash;

#[test]
fn members_require_matching_digest_and_position_array() {
    for (hashed, data, expected) in [
        ("[2,7]", "[2,7]", Some(vec![2, 7])),
        ("[2,7]", "[2,8]", None),
        ("[-1]", "[-1]", None),
        ("not json", "not json", None),
    ] {
        assert_eq!(members_of(&program_hash(hashed.as_bytes()), data), expected, "{data}");
    }
}
