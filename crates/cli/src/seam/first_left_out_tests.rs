use checks::{Check, Cover, Kind};

use super::first_left_out::first_left_out;

fn check(id: &str, cover: Cover, also: &[&str]) -> Check {
    let mut c = Check::new(id.into(), "jin.toml".into(), vec!["make".into(), "test".into()], Kind::Test, cover);
    c.also = also.iter().map(|item| item.to_string()).collect();
    c
}

fn paths(items: &[&str]) -> Cover {
    Cover::Paths(items.iter().map(|item| item.to_string()).collect())
}

/// The package cover `pb` resolves to `crates/b`, `broken` fails to read, and any other package cannot be resolved.
fn package(check: &Check) -> Result<Option<Vec<String>>, String> {
    match &check.cover {
        Cover::Package(Some(name)) if name == "pb" => Ok(Some(vec!["crates/b".to_string()])),
        Cover::Package(Some(name)) if name == "broken" => Err("read failed".to_string()),
        _ => Ok(None),
    }
}

const LIB: &str = "crates/b/src/lib.rs";

/// A row: its name, the selected checks, the left-out paths and the (id, path) or error expected.
type Row<'a> = (&'a str, Vec<Check>, &'a [&'a str], Result<Option<(&'a str, &'a str)>, &'a str>);

#[test]
fn first_left_out_finds_the_first_check_taking_in_a_left_out_path() {
    let rows: Vec<Row> = vec![
        ("path item", vec![check("a", paths(&["crates/b"]), &[])], &[LIB], Ok(Some(("a", LIB)))),
        ("glob item", vec![check("a", paths(&["crates/*/src"]), &[])], &["docs/x.md", LIB], Ok(Some(("a", LIB)))),
        (
            "also path",
            vec![check("a", paths(&["crates/a"]), &["fixtures/f.json"])],
            &["crates/b/x.rs", "fixtures/f.json"],
            Ok(Some(("a", "fixtures/f.json"))),
        ),
        ("unrelated cover", vec![check("a", paths(&["crates/a"]), &[])], &[LIB], Ok(None)),
        ("repository", vec![check("a", Cover::Repository, &[])], &["docs/x.md"], Ok(Some(("a", "docs/x.md")))),
        (
            "never covered",
            vec![check("a", Cover::Repository, &[])],
            &["jin.toml", "validation/jin/x.json"],
            Ok(Some(("a", "jin.toml"))),
        ),
        (
            "validation receipt, path cover",
            vec![check("a", paths(&["crates/a"]), &[])],
            &["validation/jin/x.json"],
            Ok(Some(("a", "validation/jin/x.json"))),
        ),
        ("another check file", vec![check("a", paths(&["crates/b"]), &[])], &["crates/b/jin.toml"], Ok(None)),
        ("package resolved", vec![check("a", Cover::Package(Some("pb".into())), &[])], &[LIB], Ok(Some(("a", LIB)))),
        ("package unresolved", vec![check("a", Cover::Package(None), &[])], &[LIB], Ok(None)),
        ("nothing left out", vec![check("a", Cover::Repository, &[])], &[], Ok(None)),
        (
            "second check",
            vec![check("a", paths(&["crates/a"]), &[]), check("b", paths(&["crates/b"]), &[])],
            &[LIB],
            Ok(Some(("b", LIB))),
        ),
        (
            "check order wins",
            vec![check("a", paths(&["crates/b"]), &[]), check("b", paths(&["crates/a"]), &[])],
            &["crates/a/x.rs", "crates/b/y.rs"],
            Ok(Some(("a", "crates/b/y.rs"))),
        ),
        (
            "package read failure",
            vec![check("a", Cover::Package(Some("broken".into())), &[])],
            &[LIB],
            Err("read failed"),
        ),
        (
            "own file before package read",
            vec![check("a", Cover::Package(Some("broken".into())), &[])],
            &["jin.toml"],
            Ok(Some(("a", "jin.toml"))),
        ),
    ];
    for (name, selected, left_out, expected) in rows {
        let left_out: Vec<String> = left_out.iter().map(|path| path.to_string()).collect();
        let expected = expected
            .map(|found| found.map(|(id, path)| (id.to_string(), path.to_string())))
            .map_err(|text| text.to_string());
        assert_eq!(first_left_out(&selected, &left_out, &package), expected, "{name}");
    }
}
