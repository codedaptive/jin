use std::collections::BTreeMap;

use super::parse_gitlinks::parse_gitlinks;

const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";
const C: &str = "3333333333333333333333333333333333333333";

/// A row: its name, the `ls-files -s` output and the paths with the commits they must map to.
type Row<'a> = (&'a str, String, Vec<(&'a str, &'a str)>);

#[test]
fn gitlinks_are_the_160000_records_with_their_pins() {
    let among = format!("100644 {A} 0\ta.txt\0160000 {B} 0\tsub\0100755 {C} 0\trun.sh\0");
    let stages = format!("160000 {C} 3\tsub\0160000 {B} 2\tsub\0160000 {A} 1\tsub\0");
    let stage_zero = format!("160000 {B} 1\tsub\0160000 {A} 0\tsub\0");
    let two = format!("160000 {A} 0\tone\0160000 {B} 0\ttwo\0");
    let none = format!("100644 {A} 0\ta.txt\0120000 {B} 0\tln\0");
    let rows: Vec<Row> = vec![
        ("a gitlink among files", among, vec![("sub", B)]),
        ("none", none, vec![]),
        ("empty output", String::new(), vec![]),
        ("stages: the lowest kept", stages, vec![("sub", A)]),
        ("stage 0 kept", stage_zero, vec![("sub", A)]),
        ("two gitlinks", two, vec![("one", A), ("two", B)]),
    ];
    for (name, stdout, expected) in rows {
        let expected: BTreeMap<String, String> =
            expected.into_iter().map(|(path, sha)| (path.to_owned(), sha.to_owned())).collect();
        assert_eq!(parse_gitlinks(stdout.as_bytes()).unwrap(), expected, "row {name}");
    }
}

#[test]
fn a_malformed_record_is_an_error_naming_it() {
    let rows: Vec<(&str, Vec<u8>, &str)> = vec![
        ("no tab", format!("100644 {A} 0 broken\0").into_bytes(), "broken"),
        ("missing a field", format!("160000 {A}\tshort\0").into_bytes(), "short"),
        ("not UTF-8", [format!("160000 {A} 0\tbad").as_bytes(), b"\xff"].concat(), "bad\u{fffd}"),
    ];
    for (name, stdout, named) in rows {
        let err = parse_gitlinks(&stdout).unwrap_err();
        assert!(err.contains(named), "row {name}: {err}");
    }
}
