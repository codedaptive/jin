use super::build_id_of;

const HEAD: &str = "3a1ad845c0ffee00112233445566778899aabbcc";

/// A case's name, the build script's three inputs (head, changes, packaged) and the id expected.
type Row = (&'static str, Option<&'static str>, &'static [u8], Option<&'static str>, &'static str);

#[test]
fn build_id_of_names_each_kind_of_build() {
    // h12 values from `shasum -a 256`: "abc" -> ba7816bf8f01..., "Cargo.lock\0lock\0" -> aa1d72d70842....
    let rows: [Row; 6] = [
        ("clean tree", Some(HEAD), b"", None, HEAD),
        ("clean tree with a packaged commit", Some(HEAD), b"", Some("r1"), HEAD),
        ("dirty tree", Some(HEAD), b"abc", Some("r1"), "3a1ad845c0ffee00112233445566778899aabbcc+ba7816bf8f01"),
        ("no git, packaged", None, b"abc", Some("r1"), "r1"),
        ("no git, packaged empty", None, b"", Some(""), "src+aa1d72d70842"),
        ("no git, not packaged", None, b"", None, "src+aa1d72d70842"),
    ];
    for (name, head, changes, packaged, expected) in rows {
        let id = build_id_of(head, changes, packaged, || b"Cargo.lock\0lock\0".to_vec());
        assert_eq!(id, expected, "{name}");
    }
}
