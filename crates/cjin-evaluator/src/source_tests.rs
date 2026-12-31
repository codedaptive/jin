// codechi:test zut
use crate::Evaluator;
use cjin_rows::{Row, RowSource, ABSENT, UNREADABLE, WT};
#[cfg(unix)]
use cjin_rows::{OUT, STAT};
#[cfg(windows)]
use std::collections::BTreeMap;
use std::collections::BTreeSet;
#[cfg(unix)]
use std::os::unix::net::UnixListener;

#[cfg(unix)]
#[test]
fn rows_from_reads_records_declared_outside_sockets_and_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let top = root.join("top");
    std::fs::create_dir(&top).unwrap();
    let socket = root.join("socket");
    let _listener = UnixListener::bind(&socket).unwrap();
    let file = root.join("file");
    std::fs::write(&file, "x").unwrap();
    let missing = root.join("missing");
    let eval = Evaluator::new(&top).with_outside(&[
        socket.to_str().unwrap().into(), file.to_str().unwrap().into(), missing.to_str().unwrap().into(),
    ], None);

    for (path, unreadable) in [(socket, true), (file, false), (missing, false)] {
        let name = path.to_str().unwrap();
        let rows = eval.rows_from_reads(&[path.clone()].into(), &Default::default(), &Default::default(), &Default::default(), &Default::default()).rows;
        assert_eq!(rows.len(), 1, "{name}");
        assert_eq!(rows[0].kind, OUT, "{name}");
        assert_eq!(rows[0].name, name);
        assert_eq!(rows[0].hash.starts_with(UNREADABLE), unreadable, "{name}");
    }
}

#[cfg(unix)]
fn check_read_case(case: &str) {
    use std::os::unix::fs::symlink;

    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let top = root.join("top");
    let linked_top = root.join("linked-top");
    let external = root.join("external");
    let linked_external = root.join("linked-external");
    std::fs::create_dir(&top).unwrap();
    std::fs::create_dir(&external).unwrap();
    std::fs::write(top.join("file"), "inside").unwrap();
    std::fs::write(external.join("file"), "outside").unwrap();
    symlink(&top, &linked_top).unwrap();
    symlink(&external, &linked_external).unwrap();
    symlink("loop", external.join("loop")).unwrap();
    symlink("file", external.join("final-link")).unwrap();

    let (read, declaration, kind, failed, expected) = match case {
        "included" => (top.join("file"), None, STAT, true, vec![Row::new(STAT, "file", UNREADABLE)]),
        "outside" => (external.join("file"), None, WT, true, vec![]),
        "declared" => {
            let path = external.join("file");
            let name = path.to_str().unwrap().to_owned();
            (path, Some(name.clone()), WT, true, vec![Row::new(OUT, name, UNREADABLE)])
        }
        "linked_missing" => (
            linked_top.join("missing/leaf"), None, WT, false,
            vec![Row::new(WT, "missing/leaf", ABSENT)],
        ),
        "linked_declared" => {
            let name = linked_external.join("loop/leaf").to_str().unwrap().to_owned();
            (external.join("loop/leaf"), Some(name.clone()), WT, true, vec![Row::new(OUT, name, UNREADABLE)])
        }
        "declared_final_link_written" => {
            let path = external.join("final-link");
            assert_eq!(path.canonicalize().unwrap(), external.join("file"));
            let name = path.to_str().unwrap().to_owned();
            (path, Some(name.clone()), WT, false,
                vec![Row::new(OUT, name, "797697c31229a5e8408381209f27b856d417922c")])
        }
        _ => panic!("unknown case: {case}"),
    };
    let eval = Evaluator::new(&linked_top).with_outside(&declaration.into_iter().collect::<Vec<_>>(), None);
    let reads = [read.clone()].into();
    let kinds = [(read.clone(), kind)].into();
    let failed_reads = if failed { [read.clone()].into() } else { BTreeSet::new() };
    let tracked = ["file".to_owned(), "missing/leaf".to_owned()].into();
    let created = if case == "declared_final_link_written" { [read].into() } else { BTreeSet::new() };
    let result = eval.rows_from_reads(&reads, &kinds, &failed_reads, &tracked, &created);
    assert_eq!(result.rows, expected, "{case}");
    assert!(result.untracked.is_empty(), "{case}");
    assert!(result.outputs.is_empty(), "{case}");
}

#[cfg(unix)]
macro_rules! read_cases {
    ($($name:ident: $case:literal),* $(,)?) => {
        $(#[test]
        fn $name() { check_read_case($case); })*
    };
}

#[cfg(unix)]
read_cases! {
    rows_from_reads_unresolved_included: "included",
    rows_from_reads_unresolved_undeclared_outside: "outside",
    rows_from_reads_unresolved_declared_outside: "declared",
    rows_from_reads_missing_parent_under_linked_top: "linked_missing",
    rows_from_reads_unresolved_declared_through_linked_prefix: "linked_declared",
    rows_from_reads_declared_final_link_written: "declared_final_link_written",
}

#[test]
fn private_read_under_plain_excluded_folder() {
    #[cfg(windows)]
    let (top, private, read, control) = (
        r"C:\repo", r"C:\repo\.jin", r"\\?\C:\repo\.jin\read", r"\\?\C:\repo\.jin-other\read",
    );
    #[cfg(not(windows))]
    let (top, private, read, control) = (
        "/repo", "/repo/.jin", "/repo/.jin/read", "/repo/.jin-other/read",
    );
    let eval = Evaluator::new(top.as_ref()).excluding(private.into());
    assert!(eval.private(read.as_ref()));
    assert!(!eval.private(control.as_ref()));
}

#[cfg(windows)]
#[test]
fn rows_from_reads_reserved_parent_and_plain_real_top() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path();
    let reserved = top.join("nul").join("file.txt");
    let missing = top.join("missing").join("file.txt");
    let eval = Evaluator::new(top);
    let reads = [reserved, missing].into();
    let tracked = ["nul/file.txt".to_owned(), "missing/file.txt".to_owned()].into();
    let result = eval.rows_from_reads(&reads, &BTreeMap::new(), &BTreeSet::new(), &tracked, &BTreeSet::new());
    assert_eq!(result.rows, vec![
        Row::new(WT, "missing/file.txt", ABSENT),
        Row::new(WT, "nul/file.txt", UNREADABLE),
    ]);
    assert!(result.untracked.is_empty());
    assert!(result.outputs.is_empty());
}
