use checks::{Check, Cover, Kind};
use super::covered_left_out::covered_left_out;

fn check(id: &str, cover: Cover, also: &[&str]) -> Check {
    let mut c = Check::new(id.into(), "jin.toml".into(), vec!["make".into(), "test".into()], Kind::Test, cover);
    c.also = also.iter().map(|item| item.to_string()).collect();
    c
}

fn with(mut c: Check, set: impl FnOnce(&mut Check)) -> Check {
    set(&mut c);
    c
}

fn paths(items: &[&str]) -> Cover {
    Cover::Paths(items.iter().map(|item| item.to_string()).collect())
}

fn package(check: &Check) -> Result<Option<Vec<String>>, String> {
    match &check.cover {
        Cover::Package(Some(name)) if name == "pb" => Ok(Some(vec!["crates/b".to_string()])),
        Cover::Package(Some(name)) if name == "broken" => Err("read failed".to_string()),
        _ => Ok(None),
    }
}

const LIB: &str = "crates/b/src/lib.rs";
type Row<'a> = (&'a str, Vec<Check>, &'a [&'a str], Result<Vec<(&'a str, Vec<&'a str>)>, &'a str>);

#[test]
fn covered_left_out_lists_all_paths_and_checks() {
    let rows: Vec<Row> = vec![
        ("path item", vec![check("a", paths(&["crates/b"]), &[])], &[LIB], Ok(vec![(LIB, vec!["a"])])),
        ("glob item", vec![check("a", paths(&["crates/*/src"]), &[])], &["docs/x.md", LIB], Ok(vec![(LIB, vec!["a"])])),
        ("also path", vec![check("a", paths(&["crates/a"]), &["fixtures/f.json"])], &["crates/b/x.rs", "fixtures/f.json"], Ok(vec![("fixtures/f.json", vec!["a"])])),
        ("unrelated cover", vec![check("a", paths(&["crates/a"]), &[])], &[LIB], Ok(vec![])),
        ("repository", vec![check("a", Cover::Repository, &[])], &["docs/x.md"], Ok(vec![("docs/x.md", vec!["a"])])),
        ("own and validation", vec![check("a", Cover::Repository, &[])], &["jin.toml", "validation/jin/x.json"], Ok(vec![("jin.toml", vec!["a"]), ("validation/jin/x.json", vec!["a"])])),
        ("validation receipt, path cover", vec![check("a", paths(&["crates/a"]), &[])], &["validation/jin/x.json"], Ok(vec![("validation/jin/x.json", vec!["a"])])),
        ("another check file", vec![check("a", paths(&["crates/b"]), &[])], &["crates/b/jin.toml"], Ok(vec![])),
        ("package resolved", vec![check("a", Cover::Package(Some("pb".into())), &[])], &[LIB], Ok(vec![(LIB, vec!["a"])])),
        ("package unresolved", vec![check("a", Cover::Package(None), &[])], &[LIB], Ok(vec![])),
        ("package resolved for several paths", vec![check("a", Cover::Package(Some("pb".into())), &[])], &["crates/b/z.rs", LIB], Ok(vec![(LIB, vec!["a"]), ("crates/b/z.rs", vec!["a"])])),
        ("nothing left out", vec![check("a", Cover::Repository, &[])], &[], Ok(vec![])),
        ("second check", vec![check("a", paths(&["crates/a"]), &[]), check("b", paths(&["crates/b"]), &[])], &[LIB], Ok(vec![(LIB, vec!["b"])])),
        ("check order", vec![check("a", paths(&["crates/b"]), &[]), check("b", paths(&["crates/a"]), &[])], &["crates/a/x.rs", "crates/b/y.rs"], Ok(vec![("crates/a/x.rs", vec!["b"]), ("crates/b/y.rs", vec!["a"])])),
        ("package read failure", vec![check("a", Cover::Package(Some("broken".into())), &[])], &[LIB], Err("read failed")),
        ("starts file, path cover", vec![with(check("a", paths(&["crates/a"]), &[]), |c| c.starts = Some("scripts/test.sh".into()))], &["scripts/test.sh"], Ok(vec![("scripts/test.sh", vec!["a"])])),
        ("runner pins, path cover", vec![with(check("a", paths(&["crates/a"]), &[]), |c| c.runner = Some("cargo".into()))], &["Cargo.lock", "sub/Cargo.lock"], Ok(vec![("Cargo.lock", vec!["a"])])),
        ("results file, repository", vec![with(check("a", Cover::Repository, &[]), |c| c.results = Some("out/results.xml".into()))], &["out/results.xml", "out/other.xml"], Ok(vec![("out/other.xml", vec!["a"])])),
        ("also before package read", vec![check("a", Cover::Package(Some("broken".into())), &["fixtures"])], &["fixtures/f.json"], Ok(vec![("fixtures/f.json", vec!["a"])])),
        ("own file before package read", vec![check("a", Cover::Package(Some("broken".into())), &[])], &["jin.toml"], Ok(vec![("jin.toml", vec!["a"])])),
        ("ignored pin", vec![with(check("a", paths(&["crates/a"]), &[]), |c| { c.runner = Some("cargo".into()); c.ignore = vec!["Cargo.lock".into()]; })], &["Cargo.lock"], Ok(vec![])),
        ("ignored pin named by also", vec![with(check("a", paths(&["crates/a"]), &["Cargo.lock"]), |c| { c.runner = Some("cargo".into()); c.ignore = vec!["Cargo.lock".into()]; })], &["Cargo.lock"], Ok(vec![("Cargo.lock", vec!["a"])])),
        ("ignored glob, repository", vec![with(check("a", Cover::Repository, &[]), |c| c.ignore = vec!["*.md".into()])], &["docs/x.md", "a.txt"], Ok(vec![("a.txt", vec!["a"])])),
        ("own file over ignore", vec![with(check("a", Cover::Repository, &[]), |c| c.ignore = vec!["jin.toml".into()])], &["jin.toml"], Ok(vec![("jin.toml", vec!["a"])])),
        ("ignored before package read", vec![with(check("a", Cover::Package(Some("broken".into())), &[]), |c| c.ignore = vec!["crates/b/".into()])], &[LIB], Ok(vec![])),
        ("shared path and duplicate ids", vec![check("c", Cover::Repository, &[]), check("a", Cover::Repository, &[]), check("c", Cover::Repository, &[])], &[LIB], Ok(vec![(LIB, vec!["a", "c"])])),
        ("unsorted paths", vec![check("a", Cover::Repository, &[])], &["z.txt", "a.txt", "m.txt"], Ok(vec![("a.txt", vec!["a"]), ("m.txt", vec!["a"]), ("z.txt", vec!["a"])])),
        ("duplicate paths", vec![check("a", Cover::Repository, &[])], &["b.txt", "a.txt", "b.txt"], Ok(vec![("a.txt", vec!["a"]), ("b.txt", vec!["a"])])),
    ];
    let mut failures = Vec::new();
    for (name, selected, left_out, expected) in rows {
        let left_out: Vec<String> = left_out.iter().map(|path| path.to_string()).collect();
        let expected = expected.map(|found| found.into_iter().map(|(path, ids)| {
            (path.to_string(), ids.into_iter().map(str::to_string).collect())
        }).collect()).map_err(str::to_string);
        let calls = std::cell::RefCell::new(std::collections::HashMap::new());
        let resolve = |check: &Check| {
            *calls.borrow_mut().entry(check.id.clone()).or_insert(0) += 1;
            package(check)
        };
        let got = covered_left_out(&selected, &left_out, &resolve);
        if calls.borrow().values().any(|count| *count > 1)
            || (name.ends_with("before package read") && !calls.borrow().is_empty()) {
            failures.push(format!("{name}: package calls {:?}", calls.borrow()));
        }
        if got != expected { failures.push(format!("{name}: got {got:?}, expected {expected:?}")); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
