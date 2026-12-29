// codechi:test zut
use super::rewrite_rows;
use cjin_rows::Row;

#[test]
fn rewrites_only_env_values_and_normalizes_absences() {
    let mut rows = [
        Row::new("env", "VARIABLE", "abc"),
        Row::new("file", "source", "content"),
        Row::new("env", "ABSENT", "-"),
        Row::new("env", "VARIABLE", "abc"),
    ];
    rewrite_rows(&mut rows);
    let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(rows, [
        Row::new("env", "VARIABLE", digest),
        Row::new("file", "source", "content"),
        Row::new("env", "ABSENT", "unset"),
        Row::new("env", "VARIABLE", digest),
    ]);
}
